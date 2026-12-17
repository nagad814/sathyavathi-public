use santi_types::issues::{Page, PageParams};
use santi_types::memory::{
    Context, ContextQuery, ContextReason, CreateMemory, DreamReport, Memory, MemoryFilter,
    SupersedeMemory, UpdateMemory,
};
use santi_types::projects::MemberRole;
use sqlx::{PgConnection, PgPool};

use super::embed::Provider;
use super::{domain, dream, repo};
use crate::error::AppError;
use crate::issues;
use crate::members::Member;
use crate::pagination::{into_page, page_limit};

/// The issue a memory is about: a key of this project naming an issue that exists.
async fn issue_id(
    conn: &mut PgConnection,
    member: &Member,
    key: Option<&str>,
) -> Result<Option<i64>, AppError> {
    let Some(key) = key else {
        return Ok(None);
    };
    let number = issues::domain::parse_issue_key("issue", &member.project_key, key)?;
    issues::repo::find_id(conn, member.project_id, number)
        .await?
        .map(Some)
        .ok_or(AppError::NotFound)
}

/// The memory the caller set out to change: one they can read, that is theirs or shared.
async fn editable(
    conn: &mut PgConnection,
    member: &Member,
    id: i64,
) -> Result<repo::Found, AppError> {
    let found = repo::find(conn, member.project_id, member.user_id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    domain::check_edit(member.role, member.user_id, found.author_id)?;
    Ok(found)
}

fn unique(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .is_some_and(|error| error.is_unique_violation())
}

fn same_text(error: sqlx::Error) -> AppError {
    if unique(&error) {
        return domain::same_text();
    }
    error.into()
}

/// The floor a semantic neighbour must clear to be fetched at all (D69); which of them join
/// the results is `embed::keep_similar`'s call, made against the best hit.
const SEMANTIC_FLOOR: f32 = 0.10;
/// At most this many meaning-only matches join one search.
const SEMANTIC_MAX: usize = 10;

/// D69: embed a saved memory's text when a provider is configured. Best effort: a provider
/// outage leaves the memory word-searchable and dreaming fills the embedding in later.
async fn embed_into(pool: &PgPool, provider: Option<&Provider>, id: i64, text: &str) {
    let Some(provider) = provider else { return };
    match provider.embed(text).await {
        Ok(vector) => {
            let Ok(mut conn) = pool.acquire().await else {
                return;
            };
            if let Err(error) = repo::set_embedding(&mut conn, id, &vector).await {
                tracing::warn!(memory_id = id, "embedding a memory failed: {error}");
            }
        }
        Err(error) => tracing::warn!(memory_id = id, "embedding a memory failed: {error}"),
    }
}

/// D69: the semantic neighbours of a search text that word search did not already return.
async fn semantic(
    pool: &PgPool,
    provider: Option<&Provider>,
    member: &Member,
    kind: Option<santi_types::memory::MemoryKind>,
    scope: Option<santi_types::memory::MemoryScope>,
    text: &str,
) -> Vec<Memory> {
    let Some(provider) = provider else {
        return Vec::new();
    };
    let Ok(query) = provider.embed(text).await else {
        return Vec::new();
    };
    if query.is_empty() {
        return Vec::new();
    }
    let mut conn = match pool.acquire().await {
        Ok(conn) => conn,
        Err(_) => return Vec::new(),
    };
    let neighbours = match repo::semantic_neighbors(
        &mut conn,
        member.project_id,
        member.user_id,
        kind,
        scope,
        &query,
        SEMANTIC_FLOOR,
        50,
    )
    .await
    {
        Ok(rows) => rows,
        Err(_) => return Vec::new(),
    };
    let Some((_, best)) = neighbours.first() else {
        return Vec::new();
    };
    let best = *best;
    neighbours
        .into_iter()
        .filter(|(_, similarity)| super::embed::keep_similar(*similarity, best))
        .take(SEMANTIC_MAX)
        .map(|(found, _)| Memory::from(found))
        .collect()
}

/// D64: a new memory. The same text as a current memory of the same scope adds nothing: that one
/// is answered instead, with `false`.
pub async fn create(
    pool: &PgPool,
    provider: Option<&Provider>,
    member: &Member,
    input: CreateMemory,
) -> Result<(bool, Memory), AppError> {
    let text = domain::check_text(&input.text)?;
    let mut conn = pool.acquire().await?;
    let issue_id = issue_id(&mut conn, member, input.issue.as_deref()).await?;
    let new = repo::NewMemory {
        project_id: member.project_id,
        author_id: member.user_id,
        kind: input.kind,
        scope: input.scope,
        text: &text,
        issue_id,
        pinned: input.pinned,
    };
    let memory = match repo::insert(&mut conn, &new).await {
        Ok(memory) => {
            let embedded = (memory.id, memory.text.clone());
            embed_into(pool, provider, embedded.0, &embedded.1).await;
            return Ok((true, memory));
        }
        Err(error) if unique(&error) => repo::find_current_by_text(
            &mut conn,
            member.project_id,
            member.user_id,
            input.scope,
            &text,
        )
        .await?
        .ok_or(AppError::NotFound)?,
        Err(error) => return Err(error.into()),
    };
    Ok((false, memory))
}

pub async fn get(pool: &PgPool, member: &Member, id: i64) -> Result<Memory, AppError> {
    let mut conn = pool.acquire().await?;
    repo::find(&mut conn, member.project_id, member.user_id, id)
        .await?
        .map(Memory::from)
        .ok_or(AppError::NotFound)
}

/// D64: the caller's memories, project and private, newest first by id; with `q`, the memories
/// holding every content word of the text, best first, and no next page.
pub async fn list(
    pool: &PgPool,
    provider: Option<&Provider>,
    member: &Member,
    filter: MemoryFilter,
    page: PageParams,
) -> Result<Page<Memory>, AppError> {
    let mut conn = pool.acquire().await?;
    let selection = domain::select(&filter);
    let text = filter
        .q
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty());
    let Some(text) = text else {
        return listed(&mut conn, member, &selection, page).await;
    };
    let limit = domain::top_limit(page.limit)?;
    let terms = domain::terms(text)?;
    let mut items = repo::search(
        &mut conn,
        member.project_id,
        member.user_id,
        &selection,
        &terms,
        limit,
    )
    .await?;
    // D69: with a provider, close-by meaning joins the word matches (current memories only;
    // a history search stays word-based).
    if selection.current && selection.issue.is_none() {
        let known: Vec<i64> = items.iter().map(|memory| memory.id).collect();
        for neighbour in semantic(
            pool,
            provider,
            member,
            selection.kind,
            selection.scope,
            text,
        )
        .await
        {
            if items.len() >= limit as usize {
                break;
            }
            if !known.contains(&neighbour.id) {
                items.push(neighbour);
            }
        }
    }
    Ok(Page {
        items,
        next_cursor: None,
    })
}

async fn listed(
    conn: &mut PgConnection,
    member: &Member,
    selection: &domain::Selection,
    page: PageParams,
) -> Result<Page<Memory>, AppError> {
    let limit = page_limit(page.limit)?;
    let rows = repo::list(
        conn,
        member.project_id,
        member.user_id,
        selection,
        page.cursor,
        limit + 1,
    )
    .await?;
    Ok(into_page(rows, limit, |memory| memory.id))
}

/// D64: the memories to read before a task: the pinned ones, then those about the issue and
/// about the issues linked to it, then matches for the text, or else the newest ones.
pub async fn context(
    pool: &PgPool,
    provider: Option<&Provider>,
    member: &Member,
    query: ContextQuery,
) -> Result<Context, AppError> {
    let limit = domain::top_limit(query.limit)?;
    let terms = domain::terms(query.q.as_deref().unwrap_or_default())?;
    let mut conn = pool.acquire().await?;
    let issue = match query.issue {
        None => None,
        Some(number) => Some((
            number,
            issues::repo::find_id(&mut conn, member.project_id, number)
                .await?
                .ok_or(AppError::NotFound)?,
        )),
    };
    let rows = repo::context(
        &mut conn,
        member.project_id,
        member.user_id,
        issue.map(|(_, id)| id),
        &terms,
        limit,
    )
    .await?;
    let mut fetched: Vec<(Memory, ContextReason)> = rows
        .into_iter()
        .map(|row| {
            let reason = match row.section {
                0 => ContextReason::Pinned,
                1 if row.own == Some(true) => ContextReason::Issue,
                1 => ContextReason::Linked,
                2 => ContextReason::Recent,
                _ => ContextReason::Match,
            };
            (Memory::from(row), reason)
        })
        .collect();
    if terms.phrase.is_some() || terms.words.iter().any(|word| word.is_some()) {
        let known: Vec<i64> = fetched.iter().map(|(memory, _)| memory.id).collect();
        for neighbour in semantic(
            pool,
            provider,
            member,
            None,
            None,
            query.q.as_deref().unwrap_or_default(),
        )
        .await
        {
            if !known.contains(&neighbour.id) {
                fetched.push((neighbour, ContextReason::Match));
            }
        }
    }
    // D70/D71: the documents and open action items to read with the memories, gathered the
    // same way: pinned, about the issue and its links, matching, or the newest accepted.
    let (documents, action_items) = crate::documents::service::gather(
        &mut conn,
        member,
        issue.map(|(_, id)| id),
        query.q.as_deref(),
    )
    .await?;
    Ok(Context {
        project_key: member.project_key.clone(),
        issue_key: issue.map(|(number, _)| format!("{}-{}", member.project_key, number)),
        memories: domain::assemble(limit, fetched),
        documents,
        action_items,
    })
}

/// D64: the text, the kind, the scope, the issue or the pin of a memory; a change that changes
/// nothing returns the memory untouched.
pub async fn update(
    pool: &PgPool,
    provider: Option<&Provider>,
    member: &Member,
    id: i64,
    change: UpdateMemory,
) -> Result<Memory, AppError> {
    let text = change.text.as_deref().map(domain::check_text).transpose()?;
    let mut tx = pool.begin().await?;
    let current = editable(&mut tx, member, id).await?;
    let next_text = text.clone().unwrap_or(current.text.clone());
    let next_kind = change.kind.unwrap_or(current.kind);
    let next_scope = change.scope.unwrap_or(current.scope);
    let next_pinned = change.pinned.unwrap_or(current.pinned);
    // `issue` absent keeps it, `null` clears it, a key sets it. The key is how the issue reads
    // once saved, to tell a change from the same issue sent again.
    let (issue, same_issue) = match change.issue {
        None => (None, true),
        Some(None) => (Some(None), current.issue_key.is_none()),
        Some(Some(key)) => {
            let number = issues::domain::parse_issue_key("issue", &member.project_key, &key)?;
            let saved = format!("{}-{}", member.project_key, number);
            let id = issue_id(&mut tx, member, Some(&key)).await?;
            (
                Some(id),
                current.issue_key.as_deref() == Some(saved.as_str()),
            )
        }
    };
    let same = next_text == current.text
        && next_kind == current.kind
        && next_scope == current.scope
        && next_pinned == current.pinned
        && same_issue;
    if same {
        return Ok(current.into());
    }
    if let Some(issue) = issue {
        repo::set_issue(&mut tx, id, issue).await?;
    }
    let memory = repo::update(&mut tx, id, next_kind, next_scope, &next_text, next_pinned)
        .await
        .map_err(same_text)?;
    tx.commit().await?;
    if next_text != current.text {
        let text = memory.text.clone();
        embed_into(pool, provider, memory.id, &text).await;
    }
    Ok(memory)
}

pub async fn delete(pool: &PgPool, member: &Member, id: i64) -> Result<(), AppError> {
    let mut conn = pool.acquire().await?;
    editable(&mut conn, member, id).await?;
    repo::delete(&mut conn, member.project_id, member.user_id, id).await?;
    Ok(())
}

/// D64: the memory stops counting from now on and stays readable as history.
pub async fn retire(pool: &PgPool, member: &Member, id: i64) -> Result<(), AppError> {
    let mut conn = pool.acquire().await?;
    let current = editable(&mut conn, member, id).await?;
    if current.retired_at.is_some() {
        return Err(domain::already_retired());
    }
    repo::retire(&mut conn, id).await?;
    Ok(())
}

/// D64: a new memory takes the old one's place; what the request leaves out comes from the old
/// one, which stops counting in the same transaction.
pub async fn supersede(
    pool: &PgPool,
    provider: Option<&Provider>,
    member: &Member,
    id: i64,
    input: SupersedeMemory,
) -> Result<Memory, AppError> {
    let text = domain::check_text(&input.text)?;
    let mut tx = pool.begin().await?;
    let old = editable(&mut tx, member, id).await?;
    if old.retired_at.is_some() {
        return Err(domain::already_retired());
    }
    if text == old.text {
        return Err(AppError::invalid(
            "text",
            "must differ from the text of the memory it replaces",
        ));
    }
    let issue_id = match input.issue {
        Some(Some(key)) => issue_id(&mut tx, member, Some(&key)).await?,
        Some(None) => None,
        None => old.issue_id,
    };
    let new = repo::NewMemory {
        project_id: member.project_id,
        author_id: member.user_id,
        kind: input.kind.unwrap_or(old.kind),
        scope: input.scope.unwrap_or(old.scope),
        text: &text,
        issue_id,
        pinned: input.pinned.unwrap_or(old.pinned),
    };
    let memory = repo::insert(&mut tx, &new).await.map_err(same_text)?;
    repo::retire(&mut tx, id).await?;
    tx.commit().await?;
    let text = memory.text.clone();
    embed_into(pool, provider, memory.id, &text).await;
    Ok(memory)
}

/// D69: one dreaming pass over the caller's project (admins only): embed what has no
/// embedding yet, then retire near-duplicates. The scheduled worker runs the same pass
/// without a caller.
pub async fn dream(
    pool: &PgPool,
    provider: Option<&Provider>,
    member: &Member,
) -> Result<DreamReport, AppError> {
    if member.role != MemberRole::Admin {
        return Err(AppError::Forbidden);
    }
    Ok(dream::dream(pool, provider, member.project_id, &member.project_key).await?)
}
