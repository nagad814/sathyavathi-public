use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use santi_types::Problem;
use santi_types::issues::{Page, PageParams};
use santi_types::memory::{
    Context, ContextQuery, CreateMemory, DreamReport, Memory, MemoryFilter, SupersedeMemory,
    UpdateMemory,
};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::service;
use crate::AppState;
use crate::error::AppError;
use crate::extract::{JsonBody, PathParams, QueryParams};
use crate::members::Member;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_memories, create_memory))
        .routes(routes!(get_memory, update_memory, delete_memory))
        .routes(routes!(retire_memory))
        .routes(routes!(supersede_memory))
        .routes(routes!(get_context))
        .routes(routes!(dream_memories))
}

#[utoipa::path(get, path = "/api/projects/{key}/memories", tag = "memory",
    params(("key" = String, Path, description = "Project key"), MemoryFilter, PageParams),
    responses(
        (status = 200, body = Page<Memory>, description = "The caller's memories, project and private, newest first by id (D29). With `q`, the memories holding every content word of the text, a phrase match first, then the shorter text, then the newer one; at most 50, and no next page (D64)"),
        (status = 400, body = Problem, content_type = "application/problem+json", description = "Unparsable query value"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json", description = "Limit out of range; with `q` over 50, or `q` over 2000 characters")))]
pub async fn list_memories(
    State(state): State<AppState>,
    member: Member,
    QueryParams(filter): QueryParams<MemoryFilter>,
    QueryParams(page): QueryParams<PageParams>,
) -> Result<Json<Page<Memory>>, AppError> {
    Ok(Json(
        service::list(
            &state.pool,
            state.embedding.as_deref(),
            &member,
            filter,
            page,
        )
        .await?,
    ))
}

#[utoipa::path(post, path = "/api/projects/{key}/memories", tag = "memory", request_body = CreateMemory,
    params(("key" = String, Path, description = "Project key")),
    responses(
        (status = 201, body = Memory, description = "Kept"),
        (status = 200, body = Memory, description = "A current memory of the same scope already has this text: that one, unchanged (D64)"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json", description = "Not a member, or `issue` names no issue of this project"),
        (status = 409, body = Problem, content_type = "application/problem+json", description = "`project-archived`"),
        (status = 422, body = Problem, content_type = "application/problem+json", description = "`text` is blank or over 2000 characters; `issue` is not a key of this project")))]
pub async fn create_memory(
    State(state): State<AppState>,
    member: Member,
    JsonBody(input): JsonBody<CreateMemory>,
) -> Result<(StatusCode, Json<Memory>), AppError> {
    let (created, memory) =
        service::create(&state.pool, state.embedding.as_deref(), &member, input).await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(memory)))
}

#[utoipa::path(get, path = "/api/projects/{key}/memories/{id}", tag = "memory",
    params(
        ("key" = String, Path, description = "Project key"),
        ("id" = i64, Path, description = "Memory id")),
    responses(
        (status = 200, body = Memory),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json", description = "No such memory the caller can read: another project's, or another person's private one")))]
pub async fn get_memory(
    State(state): State<AppState>,
    member: Member,
    PathParams((_key, id)): PathParams<(String, i64)>,
) -> Result<Json<Memory>, AppError> {
    Ok(Json(service::get(&state.pool, &member, id).await?))
}

#[utoipa::path(patch, path = "/api/projects/{key}/memories/{id}", tag = "memory", request_body = UpdateMemory,
    params(
        ("key" = String, Path, description = "Project key"),
        ("id" = i64, Path, description = "Memory id")),
    responses(
        (status = 200, body = Memory, description = "Absent fields untouched; `null` clears `issue`; a change that changes nothing returns the memory as it was"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json", description = "Neither an admin nor the author"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json", description = "`project-archived`; `memory-exists`: another current memory of the scope would then have this text"),
        (status = 422, body = Problem, content_type = "application/problem+json")))]
pub async fn update_memory(
    State(state): State<AppState>,
    member: Member,
    PathParams((_key, id)): PathParams<(String, i64)>,
    JsonBody(change): JsonBody<UpdateMemory>,
) -> Result<Json<Memory>, AppError> {
    Ok(Json(
        service::update(&state.pool, state.embedding.as_deref(), &member, id, change).await?,
    ))
}

#[utoipa::path(delete, path = "/api/projects/{key}/memories/{id}", tag = "memory",
    params(
        ("key" = String, Path, description = "Project key"),
        ("id" = i64, Path, description = "Memory id")),
    responses(
        (status = 204, description = "Deleted for good"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json", description = "Neither an admin nor the author"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json", description = "`project-archived`")))]
pub async fn delete_memory(
    State(state): State<AppState>,
    member: Member,
    PathParams((_key, id)): PathParams<(String, i64)>,
) -> Result<StatusCode, AppError> {
    service::delete(&state.pool, &member, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/projects/{key}/memories/{id}/retire", tag = "memory",
    params(
        ("key" = String, Path, description = "Project key"),
        ("id" = i64, Path, description = "Memory id")),
    responses(
        (status = 204, description = "Retired: it stops counting and stays readable as history, out of context (D64)"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json", description = "Neither an admin nor the author"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json", description = "`project-archived`; `memory-retired`: already replaced or retired")))]
pub async fn retire_memory(
    State(state): State<AppState>,
    member: Member,
    PathParams((_key, id)): PathParams<(String, i64)>,
) -> Result<StatusCode, AppError> {
    service::retire(&state.pool, &member, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/projects/{key}/memories/{id}/supersede", tag = "memory", request_body = SupersedeMemory,
    params(
        ("key" = String, Path, description = "Project key"),
        ("id" = i64, Path, description = "The memory being replaced")),
    responses(
        (status = 201, body = Memory, description = "The new memory; the old one is retired in the same transaction"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json", description = "Neither an admin nor the author"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json", description = "`project-archived`; `memory-retired`: already replaced or retired; `memory-exists`: another current memory of the scope has the new text"),
        (status = 422, body = Problem, content_type = "application/problem+json", description = "`text` is blank, over 2000 characters, or the text of the memory it replaces; `issue` is not a key of this project")))]
pub async fn supersede_memory(
    State(state): State<AppState>,
    member: Member,
    PathParams((_key, id)): PathParams<(String, i64)>,
    JsonBody(input): JsonBody<SupersedeMemory>,
) -> Result<(StatusCode, Json<Memory>), AppError> {
    let memory =
        service::supersede(&state.pool, state.embedding.as_deref(), &member, id, input).await?;
    Ok((StatusCode::CREATED, Json(memory)))
}

#[utoipa::path(get, path = "/api/projects/{key}/context", tag = "memory",
    params(("key" = String, Path, description = "Project key"), ContextQuery),
    responses(
        (status = 200, body = Context, description = "Memories to read before a task, each once: the pinned ones, then those about the issue and about the issues linked to it, then matches for `q`, or else the newest (D64)"),
        (status = 400, body = Problem, content_type = "application/problem+json", description = "Unparsable query value"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json", description = "Not a member, or `issue` names no issue of this project"),
        (status = 422, body = Problem, content_type = "application/problem+json", description = "Limit out of range, or `q` over 2000 characters")))]
pub async fn get_context(
    State(state): State<AppState>,
    member: Member,
    QueryParams(query): QueryParams<ContextQuery>,
) -> Result<Json<Context>, AppError> {
    Ok(Json(
        service::context(&state.pool, state.embedding.as_deref(), &member, query).await?,
    ))
}

#[utoipa::path(post, path = "/api/projects/{key}/memories/dream", tag = "memory",
    params(("key" = String, Path, description = "Project key")),
    responses(
        (status = 200, body = DreamReport, description = "One dreaming pass (D69): embeddings filled in, near-duplicates retired"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json", description = "Only a project admin may dream"),
        (status = 404, body = Problem, content_type = "application/problem+json", description = "Not a member")))]
pub async fn dream_memories(
    State(state): State<AppState>,
    member: Member,
) -> Result<Json<DreamReport>, AppError> {
    Ok(Json(
        service::dream(&state.pool, state.embedding.as_deref(), &member).await?,
    ))
}
