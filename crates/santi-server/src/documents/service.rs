use santi_types::documents::{
    ContextDocument, ConvertDocumentItem, CreateDocument, Document, DocumentContextReason,
    DocumentFilter, DocumentItem, DocumentItemFilter, DocumentStatus, Revision, RevisionSummary,
    UpdateDocument,
};
use santi_types::issues::{CreateIssue, Page, PageParams};
use sqlx::{PgConnection, PgPool};

use super::{domain, repo};
use crate::error::AppError;
use crate::issues;
use crate::members::Member;
use crate::pagination::{into_page, page_limit};

/// The issue a document is about: a key of this project naming an issue that exists.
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

/// The issue a checklist line names, when it names one of this project; a key of another
/// project is just text (D71).
async fn referenced_issue(
    conn: &mut PgConnection,
    member: &Member,
    reference: Option<&str>,
) -> Option<i64> {
    let reference = reference?;
    let number = issues::domain::parse_issue_key("issue", &member.project_key, reference).ok()?;
    issues::repo::find_id(conn, member.project_id, number)
        .await
        .ok()
        .flatten()
}

/// The sprint a document plans or records: a sprint of this project's board.
async fn sprint_id(
    conn: &mut PgConnection,
    member: &Member,
    sprint_id: Option<i64>,
) -> Result<Option<i64>, AppError> {
    let Some(sprint_id) = sprint_id else {
        return Ok(None);
    };
    crate::sprints::repo::find_sprint(conn, member.board_id, sprint_id)
        .await?
        .map(|sprint| sprint.id)
        .map(Some)
        .ok_or(AppError::NotFound)
}

/// A parent or superseded document: one of this project, not the document itself, and not
/// one that would close a loop back to it (D70).
async fn linked_document(
    conn: &mut PgConnection,
    member: &Member,
    own_id: Option<i64>,
    target: Option<i64>,
    field: &'static str,
    supersedes: bool,
) -> Result<Option<i64>, AppError> {
    let Some(target) = target else {
        return Ok(None);
    };
    if Some(target) == own_id {
        return Err(domain::cycle());
    }
    if !repo::exists(conn, member.project_id, target).await? {
        return Err(AppError::invalid(
            field,
            "must be a document of this project",
        ));
    }
    let chain = if supersedes {
        repo::supersedes_chain(conn, member.project_id, Some(target)).await?
    } else {
        repo::ancestors(conn, member.project_id, Some(target)).await?
    };
    domain::chain_refuses(&chain, own_id)?;
    Ok(Some(target))
}

/// The document the caller set out to change: one of this project that is theirs, or any
/// when they administer the project (the memory rule, D64/D70).
async fn editable(
    conn: &mut PgConnection,
    member: &Member,
    id: i64,
) -> Result<repo::Found, AppError> {
    let found = repo::find(conn, member.project_id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    crate::memory::domain::check_edit(member.role, member.user_id, found.author_id)?;
    Ok(found)
}

async fn detail(
    conn: &mut PgConnection,
    member: &Member,
    found: repo::Found,
) -> Result<Document, AppError> {
    let children = repo::children(conn, member.project_id, found.id)
        .await?
        .into_iter()
        .map(|child| child.summary())
        .collect();
    let items = repo::list_items_for_document(conn, found.id).await?;
    Ok(Document {
        summary: found.summary(),
        body: found.body,
        children,
        items,
    })
}

/// D71: match a saved body back to its action items. A line keeps its ticket when its text
/// survives the edit; a trailing ticket key links (or re-links) it; lines that went away
/// take their item with them.
async fn sync_items(
    conn: &mut PgConnection,
    member: &Member,
    document_id: i64,
    body: &str,
) -> Result<(), AppError> {
    let parsed = domain::parse_action_items(body);
    let mut stored = repo::stored_items(conn, document_id).await?;
    for (position, item) in parsed.into_iter().enumerate() {
        let position = position as i64;
        let referenced = referenced_issue(conn, member, item.ticket_ref.as_deref()).await;
        let at = stored
            .iter()
            .position(|kept| domain::item_key(&kept.title) == domain::item_key(&item.title));
        match at {
            Some(at) => {
                let kept = stored.remove(at);
                let issue_id = referenced.or(kept.issue_id);
                repo::update_item(
                    conn,
                    kept.id,
                    &item.title,
                    item.done,
                    item.due_date,
                    issue_id,
                    position,
                )
                .await?;
            }
            None => {
                repo::insert_item(
                    conn,
                    document_id,
                    &item.title,
                    item.done,
                    item.due_date,
                    referenced,
                    position,
                )
                .await?;
            }
        }
    }
    for leftover in stored {
        repo::delete_item(conn, leftover.id).await?;
    }
    Ok(())
}

/// D70: a new document. A blank plan, ADR or meeting starts from its template; superseding
/// an older document marks it superseded in the same step.
pub async fn create(
    pool: &PgPool,
    member: &Member,
    input: CreateDocument,
) -> Result<Document, AppError> {
    let title = domain::check_title(&input.title)?;
    let raw_body = domain::check_body(&input.body)?;
    let body = domain::body_for(input.kind, &raw_body);
    let icon = domain::check_icon(input.icon.as_deref())?;
    let labels = domain::check_labels(input.labels)?;
    let mut tx = pool.begin().await?;
    let issue_id = issue_id(&mut tx, member, input.issue.as_deref()).await?;
    let sprint_id = sprint_id(&mut tx, member, input.sprint_id).await?;
    let parent_id =
        linked_document(&mut tx, member, None, input.parent_id, "parent_id", false).await?;
    let supersedes_id = linked_document(
        &mut tx,
        member,
        None,
        input.supersedes_id,
        "supersedes_id",
        true,
    )
    .await?;
    let new = repo::NewDocument {
        project_id: member.project_id,
        author_id: member.user_id,
        kind: input.kind,
        status: input.status,
        title: &title,
        body: &body,
        icon: icon.as_deref(),
        labels: &labels,
        parent_id,
        issue_id,
        sprint_id,
        supersedes_id,
        pinned: input.pinned,
        date: input.date,
    };
    let id = repo::insert(&mut tx, &new).await?;
    sync_items(&mut tx, member, id, &body).await?;
    if let Some(old) = supersedes_id {
        repo::set_status(&mut tx, old, DocumentStatus::Superseded, member.user_id).await?;
    }
    let found = repo::find(&mut tx, member.project_id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let document = detail(&mut tx, member, found).await?;
    tx.commit().await?;
    Ok(document)
}

pub async fn get(pool: &PgPool, member: &Member, id: i64) -> Result<Document, AppError> {
    let mut conn = pool.acquire().await?;
    let found = repo::find(&mut conn, member.project_id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    detail(&mut conn, member, found).await
}

/// D70: the project's documents, newest first by id; with `q`, those holding the text in
/// title or body, a title match first, and no next page.
pub async fn list(
    pool: &PgPool,
    member: &Member,
    filter: DocumentFilter,
    page: PageParams,
) -> Result<Page<santi_types::documents::DocumentSummary>, AppError> {
    let selection = domain::select(&filter);
    let text = filter
        .q
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty());
    let mut conn = pool.acquire().await?;
    let Some(text) = text else {
        let limit = page_limit(page.limit)?;
        let rows = repo::list(
            &mut conn,
            member.project_id,
            &selection,
            page.cursor,
            limit + 1,
        )
        .await?;
        let summaries: Vec<_> = rows.into_iter().map(|row| row.summary()).collect();
        return Ok(into_page(summaries, limit, |doc| doc.id));
    };
    let limit = domain::top_limit(page.limit)?;
    let pattern = domain::query_pattern(text)?.ok_or(AppError::NotFound)?;
    let rows = repo::search(&mut conn, member.project_id, &selection, &pattern, limit).await?;
    Ok(Page {
        items: rows.into_iter().map(|row| row.summary()).collect(),
        next_cursor: None,
    })
}

/// D70/D71: the fields of a document; a change that changes nothing returns it untouched, a
/// change to its title, kind, status or body saves the version it leaves, and a body change
/// re-matches its action items.
pub async fn update(
    pool: &PgPool,
    member: &Member,
    id: i64,
    change: UpdateDocument,
) -> Result<Document, AppError> {
    let title = change
        .title
        .as_deref()
        .map(domain::check_title)
        .transpose()?;
    let body = change.body.as_deref().map(domain::check_body).transpose()?;
    let icon = match &change.icon {
        None => None,
        Some(icon) => Some(domain::check_icon(icon.as_deref())?),
    };
    let labels = match &change.labels {
        None => None,
        Some(labels) => Some(domain::check_labels(labels.clone())?),
    };
    let mut tx = pool.begin().await?;
    let current = editable(&mut tx, member, id).await?;
    let next_title = title.unwrap_or_else(|| current.title.clone());
    let next_body = body.unwrap_or_else(|| current.body.clone());
    let next_kind = change.kind.unwrap_or(current.kind);
    let next_status = change.status.unwrap_or(current.status);
    let next_icon = match &icon {
        None => current.icon.clone(),
        Some(icon) => icon.clone(),
    };
    let next_labels = labels.unwrap_or_else(|| current.labels.clone());
    let next_pinned = change.pinned.unwrap_or(current.pinned);
    let next_date = match change.date {
        None => current.date,
        Some(date) => date,
    };
    let next_parent = match change.parent_id {
        None => current.parent_id,
        Some(parent) => {
            linked_document(&mut tx, member, Some(id), parent, "parent_id", false).await?
        }
    };
    let next_issue = match &change.issue {
        None => current.issue_id,
        Some(issue) => issue_id(&mut tx, member, issue.as_deref()).await?,
    };
    let next_sprint = match change.sprint_id {
        None => current.sprint_id,
        Some(sprint) => sprint_id(&mut tx, member, sprint).await?,
    };
    let next_supersedes = match change.supersedes_id {
        None => current.supersedes_id,
        Some(target) => {
            linked_document(&mut tx, member, Some(id), target, "supersedes_id", true).await?
        }
    };
    let same = next_title == current.title
        && next_body == current.body
        && next_kind == current.kind
        && next_status == current.status
        && next_icon == current.icon
        && next_labels == current.labels
        && next_pinned == current.pinned
        && next_date == current.date
        && next_parent == current.parent_id
        && next_issue == current.issue_id
        && next_sprint == current.sprint_id
        && next_supersedes == current.supersedes_id;
    if same {
        return detail(&mut tx, member, current).await;
    }
    let content_changed = next_title != current.title
        || next_body != current.body
        || next_kind != current.kind
        || next_status != current.status;
    if content_changed {
        repo::snapshot(&mut tx, &current, member.user_id).await?;
    }
    repo::update(
        &mut tx,
        id,
        next_kind,
        next_status,
        &next_title,
        &next_body,
        next_icon.as_deref(),
        &next_labels,
        next_parent,
        next_issue,
        next_sprint,
        next_supersedes,
        next_pinned,
        next_date,
        member.user_id,
    )
    .await?;
    if next_body != current.body {
        sync_items(&mut tx, member, id, &next_body).await?;
    }
    if next_supersedes != current.supersedes_id
        && let Some(old) = next_supersedes
    {
        repo::set_status(&mut tx, old, DocumentStatus::Superseded, member.user_id).await?;
    }
    let found = repo::find(&mut tx, member.project_id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let document = detail(&mut tx, member, found).await?;
    tx.commit().await?;
    Ok(document)
}

pub async fn delete(pool: &PgPool, member: &Member, id: i64) -> Result<(), AppError> {
    let mut conn = pool.acquire().await?;
    editable(&mut conn, member, id).await?;
    repo::delete(&mut conn, member.project_id, id).await?;
    Ok(())
}

pub async fn revisions(
    pool: &PgPool,
    member: &Member,
    id: i64,
) -> Result<Vec<RevisionSummary>, AppError> {
    let mut conn = pool.acquire().await?;
    repo::find(&mut conn, member.project_id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(repo::list_revisions(&mut conn, id).await?)
}

pub async fn revision(
    pool: &PgPool,
    member: &Member,
    id: i64,
    revision_id: i64,
) -> Result<Revision, AppError> {
    let mut conn = pool.acquire().await?;
    repo::find(&mut conn, member.project_id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    repo::find_revision(&mut conn, id, revision_id)
        .await?
        .ok_or(AppError::NotFound)
}

/// D70: a saved version becomes the live one; the version it replaces is saved first, and
/// its action items are re-matched like any other body change.
pub async fn restore(
    pool: &PgPool,
    member: &Member,
    id: i64,
    revision_id: i64,
) -> Result<Document, AppError> {
    let mut tx = pool.begin().await?;
    let current = editable(&mut tx, member, id).await?;
    let saved = repo::find_revision(&mut tx, id, revision_id)
        .await?
        .ok_or(AppError::NotFound)?;
    repo::snapshot(&mut tx, &current, member.user_id).await?;
    repo::update(
        &mut tx,
        id,
        saved.kind,
        saved.status,
        &saved.summary.title,
        &saved.body,
        current.icon.as_deref(),
        &current.labels,
        current.parent_id,
        current.issue_id,
        current.sprint_id,
        current.supersedes_id,
        current.pinned,
        current.date,
        member.user_id,
    )
    .await?;
    sync_items(&mut tx, member, id, &saved.body).await?;
    let found = repo::find(&mut tx, member.project_id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let document = detail(&mut tx, member, found).await?;
    tx.commit().await?;
    Ok(document)
}

/// D71: a project's action items, earliest due first; with `overdue`, only the open ones
/// whose date has passed.
pub async fn list_items(
    pool: &PgPool,
    member: &Member,
    filter: DocumentItemFilter,
) -> Result<Vec<DocumentItem>, AppError> {
    let mut conn = pool.acquire().await?;
    Ok(repo::list_items(
        &mut conn,
        member.project_id,
        filter.document_id,
        filter.open,
        filter.overdue,
        filter.issue,
        200,
    )
    .await?)
}

pub fn already_converted() -> AppError {
    AppError::conflict("item-converted", "This action item is already a ticket.")
}

/// D71: turn an action item into a ticket. The ticket takes the item's title, its document's
/// sprint and labels, and a description pointing back; the ticket's key is then written onto
/// the item's line in the document, so the two stay linked from both sides. The caller must
/// be able to edit the document, checked before anything is created.
pub async fn convert_item(
    pool: &PgPool,
    member: &Member,
    id: i64,
    item_id: i64,
    input: ConvertDocumentItem,
) -> Result<DocumentItem, AppError> {
    let mut conn = pool.acquire().await?;
    let document = editable(&mut conn, member, id).await?;
    let item = repo::find_item(&mut conn, id, item_id)
        .await?
        .ok_or(AppError::NotFound)?;
    if item.issue_id.is_some() {
        return Err(already_converted());
    }
    let due = item
        .due_date
        .map(|date| format!("\n\nDue {date}."))
        .unwrap_or_default();
    let description = format!(
        "Converted from an action item in the document \"{}\".\n\n{}{due}",
        document.title, item.title
    );
    let summary = item.title.chars().take(255).collect::<String>();
    let labels = document.labels.clone();
    let sprint_id = document.sprint_id;
    drop(conn);
    let issue = issues::service::create_issue(
        pool,
        member,
        CreateIssue {
            summary,
            issue_type: input.issue_type,
            description,
            priority: input.priority,
            status_id: None,
            assignee_id: input.assignee_id,
            points: input.points,
            labels,
            parent: None,
            sprint_id,
        },
    )
    .await?;
    let body = domain::link_item_line(&document.body, item.position, &issue.key);
    update(
        pool,
        member,
        id,
        UpdateDocument {
            body: Some(body),
            ..UpdateDocument::default()
        },
    )
    .await?;
    let mut conn = pool.acquire().await?;
    repo::find_item(&mut conn, id, item_id)
        .await?
        .ok_or(AppError::NotFound)
}

/// D70/D71: what to read with a task (called from the project context, D64): up to five
/// documents — pinned, about the issue, for its sprint or about its linked issues, matching
/// the text, or else the newest accepted — and up to ten open action items: overdue ones,
/// those on the issue or its links, and those matching the text.
pub async fn gather(
    conn: &mut PgConnection,
    member: &Member,
    issue_id: Option<i64>,
    text: Option<&str>,
) -> Result<(Vec<ContextDocument>, Vec<DocumentItem>), AppError> {
    let (sprint_id, linked) = match issue_id {
        Some(issue) => repo::issue_context(conn, member.project_id, issue).await?,
        None => (None, Vec::new()),
    };
    let pattern = match text.filter(|text| !text.trim().is_empty()) {
        Some(text) => domain::query_pattern(text)?,
        None => None,
    };
    let mut picked: Vec<(repo::Found, DocumentContextReason)> = Vec::new();
    let take = |found: Vec<repo::Found>,
                reason: DocumentContextReason,
                picked: &mut Vec<(repo::Found, DocumentContextReason)>| {
        for doc in found {
            if picked.len() < 5 && !picked.iter().any(|(kept, _)| kept.id == doc.id) {
                picked.push((doc, reason));
            }
        }
    };
    let pinned = repo::context_section(
        &mut *conn,
        member.project_id,
        "d.pinned",
        None,
        &[],
        None,
        None,
        5,
    )
    .await?;
    take(pinned, DocumentContextReason::Pinned, &mut picked);
    if let Some(issue) = issue_id {
        let about = repo::context_section(
            &mut *conn,
            member.project_id,
            "d.issue_id = $2",
            Some(issue),
            &[],
            None,
            None,
            5,
        )
        .await?;
        take(about, DocumentContextReason::Issue, &mut picked);
    }
    let around = repo::context_section(
        &mut *conn,
        member.project_id,
        "(d.sprint_id = $4 OR d.issue_id = ANY($3::bigint[]))",
        None,
        &linked,
        sprint_id,
        None,
        5,
    )
    .await?;
    take(around, DocumentContextReason::Sprint, &mut picked);
    if picked.len() < 5 {
        match &pattern {
            Some(pattern) => {
                let matched = repo::context_section(
                    &mut *conn,
                    member.project_id,
                    "(d.title ILIKE $5 OR d.body ILIKE $5)",
                    None,
                    &[],
                    None,
                    Some(pattern),
                    5,
                )
                .await?;
                take(matched, DocumentContextReason::Match, &mut picked);
            }
            None => {
                let recent = repo::context_section(
                    &mut *conn,
                    member.project_id,
                    "d.status = 'accepted'",
                    None,
                    &[],
                    None,
                    None,
                    5,
                )
                .await?;
                take(recent, DocumentContextReason::Recent, &mut picked);
            }
        }
    }
    let items = repo::context_items(
        &mut *conn,
        member.project_id,
        issue_id,
        &linked,
        pattern.as_deref(),
        10,
    )
    .await?;
    Ok((
        picked
            .into_iter()
            .map(|(doc, reason)| ContextDocument {
                document: doc.summary(),
                reason,
            })
            .collect(),
        items,
    ))
}
