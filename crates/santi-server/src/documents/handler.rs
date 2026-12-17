use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use santi_types::Problem;
use santi_types::documents::{
    ConvertDocumentItem, CreateDocument, Document, DocumentFilter, DocumentItem,
    DocumentItemFilter, DocumentSummary, Revision, RevisionSummary, UpdateDocument,
};
use santi_types::issues::PageParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::service;
use crate::AppState;
use crate::error::AppError;
use crate::extract::{JsonBody, PathParams, QueryParams};
use crate::members::Member;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_documents, create_document))
        .routes(routes!(list_items))
        .routes(routes!(get_document, update_document, delete_document))
        .routes(routes!(convert_document_item))
        .routes(routes!(list_revisions, restore_revision))
        .routes(routes!(get_revision))
}

#[utoipa::path(get, path = "/api/projects/{key}/documents", tag = "documents",
    params(("key" = String, Path, description = "Project key"), DocumentFilter, PageParams),
    responses(
        (status = 200, body = santi_types::issues::Page<DocumentSummary>, description = "The project's documents, newest first by id (D29). With `q`, those holding the text in title or body, a title match first; at most 50 and no next page (D70)"),
        (status = 400, body = Problem, content_type = "application/problem+json", description = "Unparsable query value"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json", description = "Limit out of range; with `q` over 50, or `q` over 500 characters")))]
pub async fn list_documents(
    State(state): State<AppState>,
    member: Member,
    QueryParams(filter): QueryParams<DocumentFilter>,
    QueryParams(page): QueryParams<PageParams>,
) -> Result<Json<santi_types::issues::Page<DocumentSummary>>, AppError> {
    Ok(Json(
        service::list(&state.pool, &member, filter, page).await?,
    ))
}

#[utoipa::path(post, path = "/api/projects/{key}/documents", tag = "documents", request_body = CreateDocument,
    params(("key" = String, Path, description = "Project key")),
    responses(
        (status = 201, body = Document, description = "Kept. A blank plan, ADR or meeting starts from its template (D70)"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json", description = "Not a member, or `issue`/`sprint_id` names nothing of this project"),
        (status = 409, body = Problem, content_type = "application/problem+json", description = "`project-archived`; `document-cycle`: the parent or superseded document would loop back"),
        (status = 422, body = Problem, content_type = "application/problem+json", description = "Title blank or over 200 characters, body over 65536 characters, a label or icon that does not fit, `parent_id`/`supersedes_id` not a document of this project, or nesting over 10 deep")))]
pub async fn create_document(
    State(state): State<AppState>,
    member: Member,
    JsonBody(input): JsonBody<CreateDocument>,
) -> Result<(StatusCode, Json<Document>), AppError> {
    let document = service::create(&state.pool, &member, input).await?;
    Ok((StatusCode::CREATED, Json(document)))
}

#[utoipa::path(get, path = "/api/projects/{key}/documents/items", tag = "documents",
    params(("key" = String, Path, description = "Project key"), DocumentItemFilter),
    responses(
        (status = 200, body = Vec<DocumentItem>, description = "The project's action items, earliest due first, each with the live status of its ticket when converted (D71)"),
        (status = 400, body = Problem, content_type = "application/problem+json", description = "Unparsable query value"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json")))]
pub async fn list_items(
    State(state): State<AppState>,
    member: Member,
    QueryParams(filter): QueryParams<DocumentItemFilter>,
) -> Result<Json<Vec<DocumentItem>>, AppError> {
    Ok(Json(
        service::list_items(&state.pool, &member, filter).await?,
    ))
}

#[utoipa::path(get, path = "/api/projects/{key}/documents/{id}", tag = "documents",
    params(
        ("key" = String, Path, description = "Project key"),
        ("id" = i64, Path, description = "Document id")),
    responses(
        (status = 200, body = Document, description = "The document with its children and action items (D70/D71)"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json")))]
pub async fn get_document(
    State(state): State<AppState>,
    member: Member,
    PathParams((_key, id)): PathParams<(String, i64)>,
) -> Result<Json<Document>, AppError> {
    Ok(Json(service::get(&state.pool, &member, id).await?))
}

#[utoipa::path(patch, path = "/api/projects/{key}/documents/{id}", tag = "documents", request_body = UpdateDocument,
    params(
        ("key" = String, Path, description = "Project key"),
        ("id" = i64, Path, description = "Document id")),
    responses(
        (status = 200, body = Document, description = "Absent fields untouched; `null` clears a nullable field; a change that changes nothing, and saves no version, returns the document as it was"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json", description = "Neither an admin nor the author"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json", description = "`project-archived`; `document-cycle`"),
        (status = 422, body = Problem, content_type = "application/problem+json")))]
pub async fn update_document(
    State(state): State<AppState>,
    member: Member,
    PathParams((_key, id)): PathParams<(String, i64)>,
    JsonBody(change): JsonBody<UpdateDocument>,
) -> Result<Json<Document>, AppError> {
    Ok(Json(
        service::update(&state.pool, &member, id, change).await?,
    ))
}

#[utoipa::path(delete, path = "/api/projects/{key}/documents/{id}", tag = "documents",
    params(
        ("key" = String, Path, description = "Project key"),
        ("id" = i64, Path, description = "Document id")),
    responses(
        (status = 204, description = "Deleted for good, with its revisions and action items; children move to the top level"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json", description = "Neither an admin nor the author"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json", description = "`project-archived`")))]
pub async fn delete_document(
    State(state): State<AppState>,
    member: Member,
    PathParams((_key, id)): PathParams<(String, i64)>,
) -> Result<StatusCode, AppError> {
    service::delete(&state.pool, &member, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/projects/{key}/documents/{id}/items/{item_id}/convert", tag = "documents", request_body = ConvertDocumentItem,
    params(
        ("key" = String, Path, description = "Project key"),
        ("id" = i64, Path, description = "Document id"),
        ("item_id" = i64, Path, description = "Action item id")),
    responses(
        (status = 201, body = DocumentItem, description = "The ticket the item became, linked; its key is written back onto the item's line in the document (D71)"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json", description = "Neither an admin nor the document's author"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json", description = "`project-archived`; `item-converted`: already a ticket"),
        (status = 422, body = Problem, content_type = "application/problem+json", description = "Points out of range, or the assignee is not a member")))]
pub async fn convert_document_item(
    State(state): State<AppState>,
    member: Member,
    PathParams((_key, id, item_id)): PathParams<(String, i64, i64)>,
    JsonBody(input): JsonBody<ConvertDocumentItem>,
) -> Result<(StatusCode, Json<DocumentItem>), AppError> {
    let item = service::convert_item(&state.pool, &member, id, item_id, input).await?;
    Ok((StatusCode::CREATED, Json(item)))
}

#[utoipa::path(get, path = "/api/projects/{key}/documents/{id}/revisions", tag = "documents",
    params(
        ("key" = String, Path, description = "Project key"),
        ("id" = i64, Path, description = "Document id")),
    responses(
        (status = 200, body = Vec<RevisionSummary>, description = "Saved versions, newest first (D70)"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json")))]
pub async fn list_revisions(
    State(state): State<AppState>,
    member: Member,
    PathParams((_key, id)): PathParams<(String, i64)>,
) -> Result<Json<Vec<RevisionSummary>>, AppError> {
    Ok(Json(service::revisions(&state.pool, &member, id).await?))
}

#[utoipa::path(get, path = "/api/projects/{key}/documents/{id}/revisions/{revision_id}", tag = "documents",
    params(
        ("key" = String, Path, description = "Project key"),
        ("id" = i64, Path, description = "Document id"),
        ("revision_id" = i64, Path, description = "Revision id")),
    responses(
        (status = 200, body = Revision),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json")))]
pub async fn get_revision(
    State(state): State<AppState>,
    member: Member,
    PathParams((_key, id, revision_id)): PathParams<(String, i64, i64)>,
) -> Result<Json<Revision>, AppError> {
    Ok(Json(
        service::revision(&state.pool, &member, id, revision_id).await?,
    ))
}

#[utoipa::path(post, path = "/api/projects/{key}/documents/{id}/revisions/{revision_id}/restore", tag = "documents",
    params(
        ("key" = String, Path, description = "Project key"),
        ("id" = i64, Path, description = "Document id"),
        ("revision_id" = i64, Path, description = "Revision id")),
    responses(
        (status = 200, body = Document, description = "The version is live again; the version it replaced was saved first (D70)"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json", description = "Neither an admin nor the author"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json", description = "`project-archived`")))]
pub async fn restore_revision(
    State(state): State<AppState>,
    member: Member,
    PathParams((_key, id, revision_id)): PathParams<(String, i64, i64)>,
) -> Result<Json<Document>, AppError> {
    Ok(Json(
        service::restore(&state.pool, &member, id, revision_id).await?,
    ))
}
