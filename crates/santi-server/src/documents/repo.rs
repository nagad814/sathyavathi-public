use chrono::{DateTime, NaiveDate, Utc};
use santi_types::boards::StatusCategory;
use santi_types::documents::{
    DocumentItem, DocumentKind, DocumentStatus, DocumentSummary, Revision, RevisionSummary,
};
use sqlx::PgConnection;
use sqlx::Row as _;

use super::domain::Selection;

/// A document as stored, with the names its reader sees. `body` is the text a listing was
/// given to excerpt (the head of the body), or the whole body on the detail read.
pub struct Found {
    pub id: i64,
    pub kind: DocumentKind,
    pub status: DocumentStatus,
    pub title: String,
    pub body: String,
    pub icon: Option<String>,
    pub labels: Vec<String>,
    pub parent_id: Option<i64>,
    pub parent_title: Option<String>,
    pub issue_id: Option<i64>,
    pub issue_key: Option<String>,
    pub issue_summary: Option<String>,
    pub sprint_id: Option<i64>,
    pub sprint_name: Option<String>,
    pub supersedes_id: Option<i64>,
    pub supersedes_title: Option<String>,
    pub superseded_by_id: Option<i64>,
    pub superseded_by_title: Option<String>,
    pub pinned: bool,
    pub date: Option<NaiveDate>,
    pub author_id: i64,
    pub author_name: String,
    pub updated_by_id: Option<i64>,
    pub updated_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

fn kind_of(text: &str) -> DocumentKind {
    match text {
        "plan" => DocumentKind::Plan,
        "adr" => DocumentKind::Adr,
        "meeting" => DocumentKind::Meeting,
        _ => DocumentKind::Document,
    }
}

fn status_of(text: &str) -> DocumentStatus {
    match text {
        "proposed" => DocumentStatus::Proposed,
        "accepted" => DocumentStatus::Accepted,
        "deprecated" => DocumentStatus::Deprecated,
        "superseded" => DocumentStatus::Superseded,
        "archived" => DocumentStatus::Archived,
        _ => DocumentStatus::Draft,
    }
}

fn kind_text(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Plan => "plan",
        DocumentKind::Adr => "adr",
        DocumentKind::Meeting => "meeting",
        DocumentKind::Document => "document",
    }
}

fn status_text(status: DocumentStatus) -> &'static str {
    match status {
        DocumentStatus::Draft => "draft",
        DocumentStatus::Proposed => "proposed",
        DocumentStatus::Accepted => "accepted",
        DocumentStatus::Deprecated => "deprecated",
        DocumentStatus::Superseded => "superseded",
        DocumentStatus::Archived => "archived",
    }
}

impl Found {
    pub fn summary(&self) -> DocumentSummary {
        DocumentSummary {
            id: self.id,
            kind: self.kind,
            status: self.status,
            title: self.title.clone(),
            excerpt: super::domain::excerpt(&self.body),
            icon: self.icon.clone(),
            labels: self.labels.clone(),
            parent_id: self.parent_id,
            parent_title: self.parent_title.clone(),
            issue_key: self.issue_key.clone(),
            issue_summary: self.issue_summary.clone(),
            sprint_id: self.sprint_id,
            sprint_name: self.sprint_name.clone(),
            supersedes_id: self.supersedes_id,
            supersedes_title: self.supersedes_title.clone(),
            superseded_by_id: self.superseded_by_id,
            superseded_by_title: self.superseded_by_title.clone(),
            pinned: self.pinned,
            date: self.date,
            author_id: self.author_id,
            author_name: self.author_name.clone(),
            updated_by_id: self.updated_by_id,
            updated_by_name: self.updated_by_name.clone(),
            created_at: self.created_at,
            updated_at: self.updated_at,
            version: self.version,
        }
    }
}

/// One document row with everything its reader sees. Runtime SQL: the tables are new in 0003,
/// past the offline query cache's baseline (as with memory embeddings in 0002).
const COLUMNS: &str = r#"d.id, d.kind, d.status, d.title, {body} AS body, d.icon, d.labels,
    d.parent_id, pt.title AS parent_title, d.issue_id,
    p.key || '-' || i.number AS issue_key, i.summary AS issue_summary,
    d.sprint_id, s.name AS sprint_name, d.supersedes_id, sup.title AS supersedes_title,
    sb.id AS superseded_by_id, sb.title AS superseded_by_title, d.pinned, d.date,
    d.author_id, a.display_name AS author_name, d.updated_by_id,
    ub.display_name AS updated_by_name, d.created_at, d.updated_at, d.version"#;

const JOINS: &str = r#"FROM document d
    JOIN project p ON p.id = d.project_id
    JOIN app_user a ON a.id = d.author_id
    LEFT JOIN app_user ub ON ub.id = d.updated_by_id
    LEFT JOIN document pt ON pt.id = d.parent_id
    LEFT JOIN issue i ON i.id = d.issue_id
    LEFT JOIN sprint s ON s.id = d.sprint_id
    LEFT JOIN document sup ON sup.id = d.supersedes_id
    LEFT JOIN LATERAL (
        SELECT n.id, n.title FROM document n
         WHERE n.supersedes_id = d.id ORDER BY n.id DESC LIMIT 1
    ) sb ON true"#;

fn row_to_found(row: &sqlx::postgres::PgRow) -> Found {
    Found {
        id: row.get("id"),
        kind: kind_of(&row.get::<String, _>("kind")),
        status: status_of(&row.get::<String, _>("status")),
        title: row.get("title"),
        body: row.get("body"),
        icon: row.get("icon"),
        labels: row.get("labels"),
        parent_id: row.get("parent_id"),
        parent_title: row.get("parent_title"),
        issue_id: row.get("issue_id"),
        issue_key: row.get("issue_key"),
        issue_summary: row.get("issue_summary"),
        sprint_id: row.get("sprint_id"),
        sprint_name: row.get("sprint_name"),
        supersedes_id: row.get("supersedes_id"),
        supersedes_title: row.get("supersedes_title"),
        superseded_by_id: row.get("superseded_by_id"),
        superseded_by_title: row.get("superseded_by_title"),
        pinned: row.get("pinned"),
        date: row.get("date"),
        author_id: row.get("author_id"),
        author_name: row.get("author_name"),
        updated_by_id: row.get("updated_by_id"),
        updated_by_name: row.get("updated_by_name"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}

fn rows(list: Vec<sqlx::postgres::PgRow>) -> Vec<Found> {
    list.iter().map(row_to_found).collect()
}

/// The document `id` of `project_id` in full body, when it exists.
pub async fn find(
    conn: &mut PgConnection,
    project_id: i64,
    id: i64,
) -> Result<Option<Found>, sqlx::Error> {
    let sql = format!(
        "SELECT {} {} WHERE d.project_id = $1 AND d.id = $2",
        COLUMNS.replace("{body}", "d.body"),
        JOINS
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(project_id)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.as_ref().map(row_to_found))
}

/// A document's ancestors through `start` (its parent first), nearest first.
pub async fn ancestors(
    conn: &mut PgConnection,
    project_id: i64,
    start: Option<i64>,
) -> Result<Vec<i64>, sqlx::Error> {
    let Some(start) = start else {
        return Ok(Vec::new());
    };
    let rows = sqlx::query(
        r#"WITH RECURSIVE chain AS (
               SELECT d.parent_id FROM document d WHERE d.id = $2 AND d.project_id = $1
               UNION ALL
               SELECT d.parent_id FROM document d
                 JOIN chain ON chain.parent_id = d.id
              WHERE d.parent_id IS NOT NULL
           )
           SELECT parent_id FROM chain WHERE parent_id IS NOT NULL"#,
    )
    .bind(project_id)
    .bind(start)
    .fetch_all(&mut *conn)
    .await?;
    let mut chain: Vec<i64> = vec![start];
    chain.extend(rows.iter().map(|row| row.get::<i64, _>("parent_id")));
    Ok(chain)
}

/// The documents `start` supersedes, nearest first, following the chain.
pub async fn supersedes_chain(
    conn: &mut PgConnection,
    project_id: i64,
    start: Option<i64>,
) -> Result<Vec<i64>, sqlx::Error> {
    let Some(start) = start else {
        return Ok(Vec::new());
    };
    let rows = sqlx::query(
        r#"WITH RECURSIVE chain AS (
               SELECT d.supersedes_id FROM document d WHERE d.id = $2 AND d.project_id = $1
               UNION ALL
               SELECT d.supersedes_id FROM document d
                 JOIN chain ON chain.supersedes_id = d.id
              WHERE d.supersedes_id IS NOT NULL
           )
           SELECT supersedes_id FROM chain WHERE supersedes_id IS NOT NULL"#,
    )
    .bind(project_id)
    .bind(start)
    .fetch_all(&mut *conn)
    .await?;
    let mut chain: Vec<i64> = vec![start];
    chain.extend(rows.iter().map(|row| row.get::<i64, _>("supersedes_id")));
    Ok(chain)
}

/// Whether a document with this id is in this project.
pub async fn exists(
    conn: &mut PgConnection,
    project_id: i64,
    id: i64,
) -> Result<bool, sqlx::Error> {
    let found =
        sqlx::query_scalar::<_, i64>("SELECT id FROM document WHERE project_id = $1 AND id = $2")
            .bind(project_id)
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(found.is_some())
}

/// Binds $2..$9 (after the project at $1); the caller binds what follows.
const FILTER: &str = r#"($2::text IS NULL OR d.kind = $2)
    AND ($3::text IS NULL OR d.status = $3)
    AND ($4::text IS NULL OR $4 = ANY(d.labels))
    AND ($5::bigint IS NULL OR i.number = $5)
    AND ($6::bigint IS NULL OR d.sprint_id = $6)
    AND ($7::bigint IS NULL OR d.parent_id = $7)
    AND (NOT $8 OR d.parent_id IS NULL)
    AND (NOT $9 OR d.pinned)"#;

fn bind_filter<'a>(
    query: sqlx::query::Query<'a, sqlx::Postgres, <sqlx::Postgres as sqlx::Database>::Arguments>,
    selection: &Selection,
) -> sqlx::query::Query<'a, sqlx::Postgres, <sqlx::Postgres as sqlx::Database>::Arguments> {
    query
        .bind(selection.kind.map(kind_text))
        .bind(selection.status.map(status_text))
        .bind(selection.label.as_deref())
        .bind(selection.issue)
        .bind(selection.sprint_id)
        .bind(selection.parent_id)
        .bind(selection.top_level)
        .bind(selection.pinned)
}

/// D70: a page of documents, newest first; `before` is the last id of the page before. Call
/// with `limit + 1` to learn whether a page follows (D29). Listings carry the head of each
/// body, enough for the excerpt.
pub async fn list(
    conn: &mut PgConnection,
    project_id: i64,
    selection: &Selection,
    before: Option<i64>,
    limit: i64,
) -> Result<Vec<Found>, sqlx::Error> {
    let sql = format!(
        "SELECT {} {} WHERE d.project_id = $1 AND ({FILTER}) AND ($10::bigint IS NULL OR d.id < $10) ORDER BY d.id DESC LIMIT $11",
        COLUMNS.replace("{body}", "left(d.body, 1024)"),
        JOINS
    );
    let query = bind_filter(
        sqlx::query(sqlx::AssertSqlSafe(sql)).bind(project_id),
        selection,
    )
    .bind(before)
    .bind(limit);
    Ok(rows(query.fetch_all(&mut *conn).await?))
}

/// D70: documents holding the text in title or body, a title match first, then the newest.
pub async fn search(
    conn: &mut PgConnection,
    project_id: i64,
    selection: &Selection,
    pattern: &str,
    limit: i64,
) -> Result<Vec<Found>, sqlx::Error> {
    let sql = format!(
        "SELECT {} {} WHERE d.project_id = $1 AND ({FILTER}) AND (d.title ILIKE $10 OR d.body ILIKE $10) ORDER BY (d.title ILIKE $10) DESC, d.id DESC LIMIT $11",
        COLUMNS.replace("{body}", "left(d.body, 1024)"),
        JOINS
    );
    let query = bind_filter(
        sqlx::query(sqlx::AssertSqlSafe(sql)).bind(project_id),
        selection,
    )
    .bind(pattern)
    .bind(limit);
    Ok(rows(query.fetch_all(&mut *conn).await?))
}

/// The documents nested directly under `parent_id`, newest first.
pub async fn children(
    conn: &mut PgConnection,
    project_id: i64,
    parent_id: i64,
) -> Result<Vec<Found>, sqlx::Error> {
    let sql = format!(
        "SELECT {} {} WHERE d.project_id = $1 AND d.parent_id = $2 ORDER BY d.id DESC",
        COLUMNS.replace("{body}", "left(d.body, 1024)"),
        JOINS
    );
    let found = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(project_id)
        .bind(parent_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows(found))
}

/// D70: a context's documents in one section: those matching `where_clause`, best first. The
/// clause binds $2 issue, $3 issue ids (array), $4 sprint and $5 search pattern; an absent
/// binding simply matches nothing.
#[allow(clippy::too_many_arguments)]
pub async fn context_section(
    conn: &mut PgConnection,
    project_id: i64,
    where_clause: &str,
    issue_id: Option<i64>,
    issue_ids: &[i64],
    sprint_id: Option<i64>,
    pattern: Option<&str>,
    limit: i64,
) -> Result<Vec<Found>, sqlx::Error> {
    let sql = format!(
        "SELECT {} {} WHERE d.project_id = $1 AND d.status <> 'archived' AND {where_clause} ORDER BY d.pinned DESC, d.id DESC LIMIT $6",
        COLUMNS.replace("{body}", "left(d.body, 1024)"),
        JOINS
    );
    let found = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(project_id)
        .bind(issue_id)
        .bind(issue_ids)
        .bind(sprint_id)
        .bind(pattern)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows(found))
}

/// D70: the sprint of an issue and the issues linked to it, for gathering a context (D64).
pub async fn issue_context(
    conn: &mut PgConnection,
    project_id: i64,
    issue_id: i64,
) -> Result<(Option<i64>, Vec<i64>), sqlx::Error> {
    let sprint_id = sqlx::query_scalar::<_, Option<i64>>(
        "SELECT sprint_id FROM issue WHERE project_id = $1 AND id = $2",
    )
    .bind(project_id)
    .bind(issue_id)
    .fetch_optional(&mut *conn)
    .await?
    .flatten();
    let rows = sqlx::query_scalar::<_, i64>(
        r#"SELECT CASE WHEN source_id = $1 THEN target_id ELSE source_id END
             FROM issue_link WHERE source_id = $1 OR target_id = $1"#,
    )
    .bind(issue_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok((sprint_id, rows))
}

/// D71: the open action items of a context: overdue ones, those on the issue or its linked
/// issues (as document or ticket), and those matching the text — earliest due first.
pub async fn context_items(
    conn: &mut PgConnection,
    project_id: i64,
    issue_id: Option<i64>,
    issue_ids: &[i64],
    pattern: Option<&str>,
    limit: i64,
) -> Result<Vec<DocumentItem>, sqlx::Error> {
    let sql = format!(
        r#"SELECT {ITEM_COLUMNS} {ITEM_JOINS}
            WHERE d.project_id = $1 AND {ITEM_OPEN}
              AND (it.due_date < current_date
                   OR $2::bigint IS NOT NULL AND (it.issue_id = $2 OR d.issue_id = $2)
                   OR it.issue_id = ANY($3::bigint[]) OR d.issue_id = ANY($3::bigint[])
                   OR $4::text IS NOT NULL AND (it.title ILIKE $4 OR d.title ILIKE $4))
            ORDER BY it.due_date NULLS LAST, it.position, it.id
            LIMIT $5"#
    );
    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(project_id)
        .bind(issue_id)
        .bind(issue_ids)
        .bind(pattern)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.iter().map(item_row).collect())
}

/// A document as it is written.
pub struct NewDocument<'a> {
    pub project_id: i64,
    pub author_id: i64,
    pub kind: DocumentKind,
    pub status: DocumentStatus,
    pub title: &'a str,
    pub body: &'a str,
    pub icon: Option<&'a str>,
    pub labels: &'a [String],
    pub parent_id: Option<i64>,
    pub issue_id: Option<i64>,
    pub sprint_id: Option<i64>,
    pub supersedes_id: Option<i64>,
    pub pinned: bool,
    pub date: Option<NaiveDate>,
}

pub async fn insert(
    conn: &mut PgConnection,
    document: &NewDocument<'_>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        r#"INSERT INTO document (project_id, author_id, kind, status, title, body, icon, labels,
                                 parent_id, issue_id, sprint_id, supersedes_id, pinned, date)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
           RETURNING id"#,
    )
    .bind(document.project_id)
    .bind(document.author_id)
    .bind(kind_text(document.kind))
    .bind(status_text(document.status))
    .bind(document.title)
    .bind(document.body)
    .bind(document.icon)
    .bind(document.labels)
    .bind(document.parent_id)
    .bind(document.issue_id)
    .bind(document.sprint_id)
    .bind(document.supersedes_id)
    .bind(document.pinned)
    .bind(document.date)
    .fetch_one(&mut *conn)
    .await
}

/// D70: the fields of a document, and who saved them.
#[allow(clippy::too_many_arguments)]
pub async fn update(
    conn: &mut PgConnection,
    id: i64,
    kind: DocumentKind,
    status: DocumentStatus,
    title: &str,
    body: &str,
    icon: Option<&str>,
    labels: &[String],
    parent_id: Option<i64>,
    issue_id: Option<i64>,
    sprint_id: Option<i64>,
    supersedes_id: Option<i64>,
    pinned: bool,
    date: Option<NaiveDate>,
    updated_by_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"UPDATE document SET kind = $2, status = $3, title = $4, body = $5, icon = $6,
               labels = $7, parent_id = $8, issue_id = $9, sprint_id = $10,
               supersedes_id = $11, pinned = $12, date = $13, updated_by_id = $14,
               version = version + 1, updated_at = now()
         WHERE id = $1"#,
    )
    .bind(id)
    .bind(kind_text(kind))
    .bind(status_text(status))
    .bind(title)
    .bind(body)
    .bind(icon)
    .bind(labels)
    .bind(parent_id)
    .bind(issue_id)
    .bind(sprint_id)
    .bind(supersedes_id)
    .bind(pinned)
    .bind(date)
    .bind(updated_by_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// D70: a replaced document stops counting as the current word on its subject.
pub async fn set_status(
    conn: &mut PgConnection,
    id: i64,
    status: DocumentStatus,
    updated_by_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE document SET status = $2, updated_by_id = $3, version = version + 1, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(status_text(status))
    .bind(updated_by_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Deletes a document; false when there is none. Children keep their place at the top level
/// through the foreign key, and revisions go with it.
pub async fn delete(
    conn: &mut PgConnection,
    project_id: i64,
    id: i64,
) -> Result<bool, sqlx::Error> {
    let deleted = sqlx::query("DELETE FROM document WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(deleted.rows_affected() == 1)
}

/// Saves the version a document is leaving, before its next one (D70).
pub async fn snapshot(
    conn: &mut PgConnection,
    found: &Found,
    editor_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"INSERT INTO document_revision (document_id, editor_id, kind, status, title, body)
           VALUES ($1, $2, $3, $4, $5, $6)"#,
    )
    .bind(found.id)
    .bind(editor_id)
    .bind(kind_text(found.kind))
    .bind(status_text(found.status))
    .bind(&found.title)
    .bind(&found.body)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// A document's saved versions, newest first, without their bodies.
pub async fn list_revisions(
    conn: &mut PgConnection,
    document_id: i64,
) -> Result<Vec<RevisionSummary>, sqlx::Error> {
    let rows = sqlx::query(
        r#"SELECT r.id, r.title, r.editor_id, e.display_name AS editor_name, r.created_at
             FROM document_revision r
             JOIN app_user e ON e.id = r.editor_id
            WHERE r.document_id = $1
            ORDER BY r.id DESC"#,
    )
    .bind(document_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .iter()
        .map(|row| RevisionSummary {
            id: row.get("id"),
            title: row.get("title"),
            editor_id: row.get("editor_id"),
            editor_name: row.get("editor_name"),
            created_at: row.get("created_at"),
        })
        .collect())
}

/// One saved version in full.
pub async fn find_revision(
    conn: &mut PgConnection,
    document_id: i64,
    revision_id: i64,
) -> Result<Option<Revision>, sqlx::Error> {
    let row = sqlx::query(
        r#"SELECT r.id, r.title, r.editor_id, e.display_name AS editor_name, r.created_at,
                  r.kind, r.status, r.body
             FROM document_revision r
             JOIN app_user e ON e.id = r.editor_id
            WHERE r.document_id = $1 AND r.id = $2"#,
    )
    .bind(document_id)
    .bind(revision_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.as_ref().map(|row| Revision {
        summary: RevisionSummary {
            id: row.get("id"),
            title: row.get("title"),
            editor_id: row.get("editor_id"),
            editor_name: row.get("editor_name"),
            created_at: row.get("created_at"),
        },
        kind: kind_of(&row.get::<String, _>("kind")),
        status: status_of(&row.get::<String, _>("status")),
        body: row.get("body"),
    }))
}

/// An action item as stored, for the sync that matches a saved body back to its items (D71).
pub struct StoredItem {
    pub id: i64,
    pub title: String,
    pub done: bool,
    pub due_date: Option<NaiveDate>,
    pub issue_id: Option<i64>,
    pub position: i64,
}

const ITEM_COLUMNS: &str = r#"it.id, it.document_id, d.title AS document_title, d.kind AS document_kind,
    it.title, it.done, it.due_date, it.issue_id,
    p.key || '-' || i.number AS issue_key, i.summary AS issue_summary,
    st.name AS issue_status_name, st.category AS issue_status_category,
    a.display_name AS issue_assignee_name,
    (st.category = 'done') AS issue_done, it.position, it.created_at, it.updated_at"#;

const ITEM_JOINS: &str = r#"FROM document_item it
    JOIN document d ON d.id = it.document_id
    JOIN project p ON p.id = d.project_id
    LEFT JOIN issue i ON i.id = it.issue_id
    LEFT JOIN status st ON st.id = i.status_id
    LEFT JOIN app_user a ON a.id = i.assignee_id"#;

fn category_of(text: Option<String>) -> Option<StatusCategory> {
    match text.as_deref() {
        Some("done") => Some(StatusCategory::Done),
        Some("in_progress") => Some(StatusCategory::InProgress),
        Some(_) => Some(StatusCategory::Todo),
        None => None,
    }
}

fn item_row(row: &sqlx::postgres::PgRow) -> DocumentItem {
    DocumentItem {
        id: row.get("id"),
        document_id: row.get("document_id"),
        document_title: row.get("document_title"),
        document_kind: kind_of(&row.get::<String, _>("document_kind")),
        title: row.get("title"),
        done: row.get("done"),
        due_date: row.get("due_date"),
        issue_id: row.get("issue_id"),
        issue_key: row.get("issue_key"),
        issue_summary: row.get("issue_summary"),
        issue_status_name: row.get("issue_status_name"),
        issue_status_category: category_of(row.get("issue_status_category")),
        issue_assignee_name: row.get("issue_assignee_name"),
        issue_done: row.get::<Option<bool>, _>("issue_done").unwrap_or(false),
        position: row.get("position"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

/// D71: an item is open while its line is unchecked and its ticket, when it has one, is not
/// in a done status. The clause binds no parameters of its own.
pub const ITEM_OPEN: &str =
    "(NOT it.done AND (it.issue_id IS NULL OR st.category IS DISTINCT FROM 'done'))";

/// D71: a document's action items in body order, with the live status of their tickets.
pub async fn list_items_for_document(
    conn: &mut PgConnection,
    document_id: i64,
) -> Result<Vec<DocumentItem>, sqlx::Error> {
    let sql = format!(
        "SELECT {ITEM_COLUMNS} {ITEM_JOINS} WHERE it.document_id = $1 ORDER BY it.position, it.id"
    );
    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(document_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.iter().map(item_row).collect())
}

/// D71: a project's action items, earliest due first (overdue ones on top), for the
/// follow-up view and the context.
#[allow(clippy::too_many_arguments)]
pub async fn list_items(
    conn: &mut PgConnection,
    project_id: i64,
    document_id: Option<i64>,
    open: bool,
    overdue: bool,
    issue_number: Option<i64>,
    limit: i64,
) -> Result<Vec<DocumentItem>, sqlx::Error> {
    let sql = format!(
        r#"SELECT {ITEM_COLUMNS} {ITEM_JOINS}
            WHERE d.project_id = $1
              AND ($2::bigint IS NULL OR it.document_id = $2)
              AND (NOT $3 OR {ITEM_OPEN})
              AND (NOT $4 OR (it.due_date < current_date AND {ITEM_OPEN}))
              AND ($5::bigint IS NULL OR i.number = $5)
            ORDER BY it.due_date NULLS LAST, it.position, it.id
            LIMIT $6"#
    );
    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(project_id)
        .bind(document_id)
        .bind(open)
        .bind(overdue)
        .bind(issue_number)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.iter().map(item_row).collect())
}

/// D71: one item of one document, for converting it; a linked ticket's key rides along.
pub async fn find_item(
    conn: &mut PgConnection,
    document_id: i64,
    item_id: i64,
) -> Result<Option<DocumentItem>, sqlx::Error> {
    let sql =
        format!("SELECT {ITEM_COLUMNS} {ITEM_JOINS} WHERE it.document_id = $1 AND it.id = $2");
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(document_id)
        .bind(item_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.as_ref().map(item_row))
}

/// The raw items of a document, for matching a newly saved body against them (D71).
pub async fn stored_items(
    conn: &mut PgConnection,
    document_id: i64,
) -> Result<Vec<StoredItem>, sqlx::Error> {
    let rows = sqlx::query(
        r#"SELECT id, title, done, due_date, issue_id, position FROM document_item
            WHERE document_id = $1 ORDER BY position, id"#,
    )
    .bind(document_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .iter()
        .map(|row| StoredItem {
            id: row.get("id"),
            title: row.get("title"),
            done: row.get("done"),
            due_date: row.get("due_date"),
            issue_id: row.get("issue_id"),
            position: row.get("position"),
        })
        .collect())
}

pub async fn insert_item(
    conn: &mut PgConnection,
    document_id: i64,
    title: &str,
    done: bool,
    due_date: Option<NaiveDate>,
    issue_id: Option<i64>,
    position: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"INSERT INTO document_item (document_id, title, done, due_date, issue_id, position)
           VALUES ($1, $2, $3, $4, $5, $6)"#,
    )
    .bind(document_id)
    .bind(title)
    .bind(done)
    .bind(due_date)
    .bind(issue_id)
    .bind(position)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn update_item(
    conn: &mut PgConnection,
    item_id: i64,
    title: &str,
    done: bool,
    due_date: Option<NaiveDate>,
    issue_id: Option<i64>,
    position: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"UPDATE document_item SET title = $2, done = $3, due_date = $4, issue_id = $5,
               position = $6, updated_at = now()
         WHERE id = $1"#,
    )
    .bind(item_id)
    .bind(title)
    .bind(done)
    .bind(due_date)
    .bind(issue_id)
    .bind(position)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn delete_item(conn: &mut PgConnection, item_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM document_item WHERE id = $1")
        .bind(item_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}
