use chrono::{DateTime, Utc};
use santi_types::auth::ExportedMemory;
use santi_types::memory::{Memory, MemoryKind, MemoryScope};
use sqlx::PgConnection;
use sqlx::Row as _;

use super::domain::{Selection, Terms};

/// A memory as its reader sees it, with the issue it is about by id.
pub struct Found {
    pub id: i64,
    pub kind: MemoryKind,
    pub scope: MemoryScope,
    pub text: String,
    pub issue_id: Option<i64>,
    pub issue_key: Option<String>,
    pub issue_summary: Option<String>,
    pub pinned: bool,
    pub author_id: i64,
    pub author_name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub retired_at: Option<DateTime<Utc>>,
}

impl From<Found> for Memory {
    fn from(found: Found) -> Memory {
        Memory {
            id: found.id,
            kind: found.kind,
            scope: found.scope,
            text: found.text,
            issue_key: found.issue_key,
            issue_summary: found.issue_summary,
            pinned: found.pinned,
            author_id: found.author_id,
            author_name: found.author_name,
            created_at: found.created_at,
            updated_at: found.updated_at,
            retired_at: found.retired_at,
        }
    }
}

/// One row of the context query: a memory and where the query picked it. `own` tells a memory
/// about the issue asked for from one about an issue linked to it.
pub struct Picked {
    pub id: i64,
    pub kind: MemoryKind,
    pub scope: MemoryScope,
    pub text: String,
    pub issue_key: Option<String>,
    pub issue_summary: Option<String>,
    pub pinned: bool,
    pub author_id: i64,
    pub author_name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub retired_at: Option<DateTime<Utc>>,
    pub section: i32,
    pub own: Option<bool>,
}

impl From<Picked> for Memory {
    fn from(picked: Picked) -> Memory {
        Memory {
            id: picked.id,
            kind: picked.kind,
            scope: picked.scope,
            text: picked.text,
            issue_key: picked.issue_key,
            issue_summary: picked.issue_summary,
            pinned: picked.pinned,
            author_id: picked.author_id,
            author_name: picked.author_name,
            created_at: picked.created_at,
            updated_at: picked.updated_at,
            retired_at: picked.retired_at,
        }
    }
}

/// The memory `user_id` can read in `project_id`: shared, or their own private one.
pub async fn find(
    conn: &mut PgConnection,
    project_id: i64,
    user_id: i64,
    id: i64,
) -> Result<Option<Found>, sqlx::Error> {
    sqlx::query_as!(
        Found,
        r#"SELECT m.id AS "id!", m.kind AS "kind: MemoryKind", m.scope AS "scope: MemoryScope",
                  m.text AS "text!", m.issue_id, p.key || '-' || i.number AS "issue_key?",
                  i.summary AS "issue_summary?", m.pinned AS "pinned!", m.author_id AS "author_id!",
                  a.display_name AS "author_name!", m.created_at AS "created_at!",
                  m.updated_at AS "updated_at!", m.retired_at AS "retired_at?"
           FROM memory m
           JOIN app_user a ON a.id = m.author_id
           LEFT JOIN issue i ON i.id = m.issue_id AND i.project_id = m.project_id
           LEFT JOIN project p ON p.id = i.project_id
           WHERE m.id = $3 AND m.project_id = $1
             AND (m.scope = 'project' OR m.author_id = $2)"#,
        project_id,
        user_id,
        id
    )
    .fetch_optional(&mut *conn)
    .await
}

/// D64: the current memory of the caller's scope with exactly this text, when a memory just
/// written turned out to repeat it.
pub async fn find_current_by_text(
    conn: &mut PgConnection,
    project_id: i64,
    user_id: i64,
    scope: MemoryScope,
    text: &str,
) -> Result<Option<Memory>, sqlx::Error> {
    sqlx::query_as!(
        Memory,
        r#"SELECT m.id AS "id!", m.kind AS "kind: MemoryKind", m.scope AS "scope: MemoryScope",
                  m.text AS "text!", p.key || '-' || i.number AS "issue_key?",
                  i.summary AS "issue_summary?", m.pinned AS "pinned!", m.author_id AS "author_id!",
                  a.display_name AS "author_name!", m.created_at AS "created_at!",
                  m.updated_at AS "updated_at!", m.retired_at AS "retired_at?"
           FROM memory m
           JOIN app_user a ON a.id = m.author_id
           LEFT JOIN issue i ON i.id = m.issue_id AND i.project_id = m.project_id
           LEFT JOIN project p ON p.id = i.project_id
           WHERE m.project_id = $1 AND m.scope = $4 AND m.retired_at IS NULL AND m.text = $3
             AND ($4 = 'project' OR m.author_id = $2)"#,
        project_id,
        user_id,
        text,
        scope as MemoryScope
    )
    .fetch_optional(&mut *conn)
    .await
}

/// D64: the caller's memories, project and private, newest first; `before` is the last id of
/// the page before. Call with `limit + 1` to learn whether a page follows (D29).
pub async fn list(
    conn: &mut PgConnection,
    project_id: i64,
    user_id: i64,
    selection: &Selection,
    before: Option<i64>,
    limit: i64,
) -> Result<Vec<Memory>, sqlx::Error> {
    sqlx::query_as!(
        Memory,
        r#"SELECT m.id AS "id!", m.kind AS "kind: MemoryKind", m.scope AS "scope: MemoryScope",
                  m.text AS "text!", p.key || '-' || i.number AS "issue_key?",
                  i.summary AS "issue_summary?", m.pinned AS "pinned!", m.author_id AS "author_id!",
                  a.display_name AS "author_name!", m.created_at AS "created_at!",
                  m.updated_at AS "updated_at!", m.retired_at AS "retired_at?"
           FROM memory m
           JOIN app_user a ON a.id = m.author_id
           LEFT JOIN issue i ON i.id = m.issue_id AND i.project_id = m.project_id
           LEFT JOIN project p ON p.id = i.project_id
           WHERE m.project_id = $1 AND (m.scope = 'project' OR m.author_id = $2)
             AND ($3::text IS NULL OR m.kind = $3)
             AND ($4::bigint IS NULL OR i.number = $4)
             AND ($5::text IS NULL OR m.scope = $5)
             AND (($6 AND m.retired_at IS NULL) OR ($7 AND m.retired_at IS NOT NULL))
             AND ($8::bigint IS NULL OR m.id < $8)
           ORDER BY m.id DESC
           LIMIT $9"#,
        project_id,
        user_id,
        selection.kind as Option<MemoryKind>,
        selection.issue,
        selection.scope as Option<MemoryScope>,
        selection.current,
        selection.retired,
        before,
        limit
    )
    .fetch_all(&mut *conn)
    .await
}

/// D64: the memories holding every word of the text, a phrase match first, then the shorter
/// text, then the newer memory.
pub async fn search(
    conn: &mut PgConnection,
    project_id: i64,
    user_id: i64,
    selection: &Selection,
    terms: &Terms,
    limit: i64,
) -> Result<Vec<Memory>, sqlx::Error> {
    sqlx::query_as!(
        Memory,
        r#"SELECT m.id AS "id!", m.kind AS "kind: MemoryKind", m.scope AS "scope: MemoryScope",
                  m.text AS "text!", p.key || '-' || i.number AS "issue_key?",
                  i.summary AS "issue_summary?", m.pinned AS "pinned!", m.author_id AS "author_id!",
                  a.display_name AS "author_name!", m.created_at AS "created_at!",
                  m.updated_at AS "updated_at!", m.retired_at AS "retired_at?"
           FROM memory m
           JOIN app_user a ON a.id = m.author_id
           LEFT JOIN issue i ON i.id = m.issue_id AND i.project_id = m.project_id
           LEFT JOIN project p ON p.id = i.project_id
           WHERE m.project_id = $1 AND (m.scope = 'project' OR m.author_id = $2)
             AND ($3::text IS NULL OR m.kind = $3)
             AND ($4::bigint IS NULL OR i.number = $4)
             AND ($5::text IS NULL OR m.scope = $5)
             AND (($6 AND m.retired_at IS NULL) OR ($7 AND m.retired_at IS NOT NULL))
             AND ($8::text IS NULL OR m.text ILIKE $8)
             AND ($9::text IS NULL OR m.text ILIKE $9)
             AND ($10::text IS NULL OR m.text ILIKE $10)
             AND ($11::text IS NULL OR m.text ILIKE $11)
           ORDER BY coalesce(m.text ILIKE $12, false) DESC, char_length(m.text), m.id DESC
           LIMIT $13"#,
        project_id,
        user_id,
        selection.kind as Option<MemoryKind>,
        selection.issue,
        selection.scope as Option<MemoryScope>,
        selection.current,
        selection.retired,
        terms.words[0].as_deref(),
        terms.words[1].as_deref(),
        terms.words[2].as_deref(),
        terms.words[3].as_deref(),
        terms.phrase.as_deref(),
        limit
    )
    .fetch_all(&mut *conn)
    .await
}

/// D64: the memories of a context, each in one of four sections: 0 the pinned ones; 1 those
/// about `issue` (first) or about an issue linked to it; 2 the newest current ones, when no
/// text was given; 3 those matching the text, best first.
pub async fn context(
    conn: &mut PgConnection,
    project_id: i64,
    user_id: i64,
    issue: Option<i64>,
    terms: &Terms,
    limit: i64,
) -> Result<Vec<Picked>, sqlx::Error> {
    sqlx::query_as!(
        Picked,
        r#"WITH pick AS (
               (SELECT 0 AS section, m.id, NULL::boolean AS own, NULL::boolean AS hit,
                       NULL::integer AS len
                  FROM memory m
                 WHERE m.project_id = $1 AND (m.scope = 'project' OR m.author_id = $2)
                   AND m.pinned AND m.retired_at IS NULL
                 ORDER BY m.id DESC LIMIT $3)
               UNION ALL
               (SELECT 1, m.id, m.issue_id = $4 AS own, NULL::boolean AS hit, NULL::integer AS len
                  FROM memory m
                 WHERE $4::bigint IS NOT NULL
                   AND m.project_id = $1 AND (m.scope = 'project' OR m.author_id = $2)
                   AND m.retired_at IS NULL AND NOT m.pinned
                   AND (m.issue_id = $4 OR m.issue_id IN (
                         SELECT CASE WHEN l.source_id = $4 THEN l.target_id ELSE l.source_id END
                           FROM issue_link l WHERE l.source_id = $4 OR l.target_id = $4))
                 ORDER BY own DESC, m.id DESC LIMIT $3)
               UNION ALL
               (SELECT 2, m.id, NULL::boolean AS own, NULL::boolean AS hit, NULL::integer AS len
                  FROM memory m
                 WHERE $5::text IS NULL
                   AND m.project_id = $1 AND (m.scope = 'project' OR m.author_id = $2)
                   AND m.retired_at IS NULL AND NOT m.pinned
                 ORDER BY m.id DESC LIMIT $3)
               UNION ALL
               (SELECT 3, m.id, NULL::boolean AS own, m.text ILIKE $9 AS hit,
                       char_length(m.text) AS len
                  FROM memory m
                 WHERE $5::text IS NOT NULL
                   AND m.project_id = $1 AND (m.scope = 'project' OR m.author_id = $2)
                   AND m.retired_at IS NULL AND NOT m.pinned
                   AND ($5::text IS NULL OR m.text ILIKE $5)
                   AND ($6::text IS NULL OR m.text ILIKE $6)
                   AND ($7::text IS NULL OR m.text ILIKE $7)
                   AND ($8::text IS NULL OR m.text ILIKE $8)
                 ORDER BY hit DESC NULLS LAST, len, m.id DESC LIMIT $3)
            )
            SELECT m.id AS "id!", m.kind AS "kind: MemoryKind", m.scope AS "scope: MemoryScope",
                   m.text AS "text!", p.key || '-' || i.number AS "issue_key?",
                   i.summary AS "issue_summary?", m.pinned AS "pinned!",
                   m.author_id AS "author_id!", a.display_name AS "author_name!",
                   m.created_at AS "created_at!", m.updated_at AS "updated_at!",
                   m.retired_at AS "retired_at?", pick.section AS "section!", pick.own AS "own?"
            FROM pick
            JOIN memory m ON m.id = pick.id
            JOIN app_user a ON a.id = m.author_id
            LEFT JOIN issue i ON i.id = m.issue_id AND i.project_id = m.project_id
            LEFT JOIN project p ON p.id = i.project_id
            ORDER BY pick.section, pick.own DESC NULLS LAST, pick.hit DESC NULLS LAST, pick.len,
                     m.id DESC"#,
        project_id,
        user_id,
        limit,
        issue,
        terms.words[0].as_deref(),
        terms.words[1].as_deref(),
        terms.words[2].as_deref(),
        terms.words[3].as_deref(),
        terms.phrase.as_deref()
    )
    .fetch_all(&mut *conn)
    .await
}

/// A memory as it is written.
pub struct NewMemory<'a> {
    pub project_id: i64,
    pub author_id: i64,
    pub kind: MemoryKind,
    pub scope: MemoryScope,
    pub text: &'a str,
    pub issue_id: Option<i64>,
    pub pinned: bool,
}

pub async fn insert(
    conn: &mut PgConnection,
    memory: &NewMemory<'_>,
) -> Result<Memory, sqlx::Error> {
    sqlx::query_as!(
        Memory,
        r#"WITH created AS (
               INSERT INTO memory (project_id, author_id, scope, kind, text, issue_id, pinned)
               VALUES ($1, $2, $3, $4, $5, $6, $7)
               RETURNING id, kind, scope, text, issue_id, pinned, author_id, created_at,
                         updated_at, retired_at)
           SELECT created.id AS "id!", created.kind AS "kind: MemoryKind",
                  created.scope AS "scope: MemoryScope", created.text AS "text!",
                  p.key || '-' || i.number AS "issue_key?", i.summary AS "issue_summary?",
                  created.pinned AS "pinned!", created.author_id AS "author_id!",
                  a.display_name AS "author_name!", created.created_at AS "created_at!",
                  created.updated_at AS "updated_at!", created.retired_at AS "retired_at?"
           FROM created
           JOIN app_user a ON a.id = created.author_id
           LEFT JOIN issue i ON i.id = created.issue_id
           LEFT JOIN project p ON p.id = i.project_id"#,
        memory.project_id,
        memory.author_id,
        memory.scope as MemoryScope,
        memory.kind as MemoryKind,
        memory.text,
        memory.issue_id,
        memory.pinned
    )
    .fetch_one(&mut *conn)
    .await
}

/// D64: the text, the kind, the scope and the pin of a memory.
pub async fn update(
    conn: &mut PgConnection,
    id: i64,
    kind: MemoryKind,
    scope: MemoryScope,
    text: &str,
    pinned: bool,
) -> Result<Memory, sqlx::Error> {
    sqlx::query_as!(
        Memory,
        r#"WITH changed AS (
               UPDATE memory SET kind = $2, scope = $3, text = $4, pinned = $5, updated_at = now()
               WHERE id = $1
               RETURNING id, kind, scope, text, issue_id, pinned, author_id, created_at,
                         updated_at, retired_at)
           SELECT changed.id AS "id!", changed.kind AS "kind: MemoryKind",
                  changed.scope AS "scope: MemoryScope", changed.text AS "text!",
                  p.key || '-' || i.number AS "issue_key?", i.summary AS "issue_summary?",
                  changed.pinned AS "pinned!", changed.author_id AS "author_id!",
                  a.display_name AS "author_name!", changed.created_at AS "created_at!",
                  changed.updated_at AS "updated_at!", changed.retired_at AS "retired_at?"
           FROM changed
           JOIN app_user a ON a.id = changed.author_id
           LEFT JOIN issue i ON i.id = changed.issue_id
           LEFT JOIN project p ON p.id = i.project_id"#,
        id,
        kind as MemoryKind,
        scope as MemoryScope,
        text,
        pinned
    )
    .fetch_one(&mut *conn)
    .await
}

/// The issue a memory is about; `None` for none.
pub async fn set_issue(
    conn: &mut PgConnection,
    id: i64,
    issue_id: Option<i64>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE memory SET issue_id = $2, updated_at = now() WHERE id = $1",
        id,
        issue_id
    )
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// D64: the memory stops counting from now on and stays readable as history. A pin only
/// matters in context, so it goes with the retirement.
pub async fn retire(conn: &mut PgConnection, id: i64) -> Result<Memory, sqlx::Error> {
    sqlx::query_as!(
        Memory,
        r#"WITH retired AS (
               UPDATE memory SET retired_at = now(), pinned = false, updated_at = now()
               WHERE id = $1
               RETURNING id, kind, scope, text, issue_id, pinned, author_id, created_at,
                         updated_at, retired_at)
           SELECT retired.id AS "id!", retired.kind AS "kind: MemoryKind",
                  retired.scope AS "scope: MemoryScope", retired.text AS "text!",
                  p.key || '-' || i.number AS "issue_key?", i.summary AS "issue_summary?",
                  retired.pinned AS "pinned!", retired.author_id AS "author_id!",
                  a.display_name AS "author_name!", retired.created_at AS "created_at!",
                  retired.updated_at AS "updated_at!", retired.retired_at AS "retired_at?"
           FROM retired
           JOIN app_user a ON a.id = retired.author_id
           LEFT JOIN issue i ON i.id = retired.issue_id
           LEFT JOIN project p ON p.id = i.project_id"#,
        id
    )
    .fetch_one(&mut *conn)
    .await
}

/// Deletes a memory the caller can read; false when there is none.
pub async fn delete(
    conn: &mut PgConnection,
    project_id: i64,
    user_id: i64,
    id: i64,
) -> Result<bool, sqlx::Error> {
    let deleted = sqlx::query!(
        "DELETE FROM memory m
          WHERE m.id = $3 AND m.project_id = $1
            AND (m.scope = 'project' OR m.author_id = $2)",
        project_id,
        user_id,
        id
    )
    .execute(&mut *conn)
    .await?;
    Ok(deleted.rows_affected() == 1)
}

/// D64: the memories shared with the project, retired ones included, for its export.
pub async fn list_shared(
    conn: &mut PgConnection,
    project_id: i64,
) -> Result<Vec<ExportedMemory>, sqlx::Error> {
    sqlx::query_as!(
        ExportedMemory,
        r#"SELECT p.key AS "project_key!", m.kind AS "kind: MemoryKind", m.text AS "text!",
                  p.key || '-' || i.number AS "issue_key?", m.pinned AS "pinned!", m.retired_at,
                  m.created_at AS "created_at!", m.updated_at AS "updated_at!"
           FROM memory m
           JOIN project p ON p.id = m.project_id
           LEFT JOIN issue i ON i.id = m.issue_id AND i.project_id = m.project_id
           WHERE m.project_id = $1 AND m.scope = 'project'
           ORDER BY m.id"#,
        project_id
    )
    .fetch_all(&mut *conn)
    .await
}

/// D45: the private memories of `user_id`, in every project, for the account's export.
pub async fn list_private_of(
    conn: &mut PgConnection,
    user_id: i64,
) -> Result<Vec<ExportedMemory>, sqlx::Error> {
    sqlx::query_as!(
        ExportedMemory,
        r#"SELECT p.key AS "project_key!", m.kind AS "kind: MemoryKind", m.text AS "text!",
                  p.key || '-' || i.number AS "issue_key?", m.pinned AS "pinned!", m.retired_at,
                  m.created_at AS "created_at!", m.updated_at AS "updated_at!"
           FROM memory m
           JOIN project p ON p.id = m.project_id
           LEFT JOIN issue i ON i.id = m.issue_id AND i.project_id = m.project_id
           WHERE m.author_id = $1 AND m.scope = 'private'
           ORDER BY m.project_id, m.id"#,
        user_id
    )
    .fetch_all(&mut *conn)
    .await
}

/// The issues of `project_id` with these numbers, as (number, id); a restore resolves the issues
/// its memories are about in the new project.
pub async fn issue_ids(
    conn: &mut PgConnection,
    project_id: i64,
    numbers: &[i64],
) -> Result<Vec<(i64, i64)>, sqlx::Error> {
    let rows = sqlx::query!(
        "SELECT number, id FROM issue WHERE project_id = $1 AND number = ANY($2::bigint[])",
        project_id,
        &numbers[..]
    )
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(|row| (row.number, row.id)).collect())
}

/// A memory of a file being restored, its issue resolved to the new project.
pub struct RestoredMemory {
    pub kind: MemoryKind,
    pub text: String,
    pub issue_id: Option<i64>,
    pub pinned: bool,
    pub retired_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// D58: the memories of a file, shared with the new project and written by its restorer.
pub async fn insert_restored(
    conn: &mut PgConnection,
    project_id: i64,
    author_id: i64,
    rows: &[RestoredMemory],
) -> Result<(), sqlx::Error> {
    let kind: Vec<MemoryKind> = rows.iter().map(|row| row.kind).collect();
    let text: Vec<String> = rows.iter().map(|row| row.text.clone()).collect();
    let issue_id: Vec<Option<i64>> = rows.iter().map(|row| row.issue_id).collect();
    let pinned: Vec<bool> = rows.iter().map(|row| row.pinned).collect();
    let retired_at: Vec<Option<DateTime<Utc>>> = rows.iter().map(|row| row.retired_at).collect();
    let created_at: Vec<DateTime<Utc>> = rows.iter().map(|row| row.created_at).collect();
    let updated_at: Vec<DateTime<Utc>> = rows.iter().map(|row| row.updated_at).collect();
    sqlx::query!(
        "INSERT INTO memory (project_id, author_id, scope, kind, text, issue_id, pinned,
                             retired_at, created_at, updated_at)
         SELECT $1, $2, 'project', r.kind, r.text, r.issue_id, r.pinned, r.retired_at,
                r.created_at, r.updated_at
         FROM unnest($3::text[], $4::text[], $5::bigint[], $6::boolean[], $7::timestamptz[],
                     $8::timestamptz[], $9::timestamptz[])
              AS r(kind, text, issue_id, pinned, retired_at, created_at, updated_at)",
        project_id,
        author_id,
        &kind[..] as &[MemoryKind],
        &text[..],
        &issue_id[..] as &[Option<i64>],
        &pinned[..],
        &retired_at[..] as &[Option<DateTime<Utc>>],
        &created_at[..],
        &updated_at[..]
    )
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// D69: store a memory's embedding (unit-normalized by the provider). Runtime SQL: the column
/// is new in 0002, past the offline query cache's baseline.
pub async fn set_embedding(
    conn: &mut PgConnection,
    id: i64,
    embedding: &[f32],
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE memory SET embedding = $2 WHERE id = $1 AND retired_at IS NULL")
        .bind(id)
        .bind(embedding)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// D69 dreaming: current memories of a project still missing an embedding, oldest first.
pub async fn without_embedding(
    conn: &mut PgConnection,
    project_id: i64,
    limit: i64,
) -> Result<Vec<(i64, String)>, sqlx::Error> {
    let rows = sqlx::query(
        r#"SELECT id, text FROM memory
            WHERE project_id = $1 AND retired_at IS NULL AND embedding IS NULL
            ORDER BY id LIMIT $2"#,
    )
    .bind(project_id)
    .bind(limit)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.iter().map(|row| (row.get(0), row.get(1))).collect())
}

/// One current memory with its embedding, for dreaming's duplicate scan (D69).
pub struct Embedded {
    pub id: i64,
    pub scope: MemoryScope,
    pub author_id: i64,
    pub pinned: bool,
    pub embedding: Vec<f32>,
}

/// D69 dreaming: every current memory of a project that has an embedding, oldest first.
pub async fn embedded_current(
    conn: &mut PgConnection,
    project_id: i64,
) -> Result<Vec<Embedded>, sqlx::Error> {
    let rows = sqlx::query(
        r#"SELECT id, scope, author_id, pinned, embedding FROM memory
            WHERE project_id = $1 AND retired_at IS NULL AND embedding IS NOT NULL
            ORDER BY id"#,
    )
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .iter()
        .map(|row| Embedded {
            id: row.get(0),
            scope: row.get(1),
            author_id: row.get(2),
            pinned: row.get(3),
            embedding: row.get(4),
        })
        .collect())
}

/// D69: the current memories of `user_id` closest to a query vector, best first. Embeddings are
/// unit-normalized, so the similarity is the dot product; a different dimension scores nothing
/// and is filtered out by the cardinality check.
#[allow(clippy::too_many_arguments)]
pub async fn semantic_neighbors(
    conn: &mut PgConnection,
    project_id: i64,
    user_id: i64,
    kind: Option<MemoryKind>,
    scope: Option<MemoryScope>,
    query: &[f32],
    threshold: f32,
    limit: i64,
) -> Result<Vec<(Found, f32)>, sqlx::Error> {
    let kind_text = kind.map(|kind| match kind {
        MemoryKind::Decision => "decision",
        MemoryKind::Preference => "preference",
        MemoryKind::Procedure => "procedure",
        MemoryKind::Fact => "fact",
    });
    let scope_text = scope.map(|scope| match scope {
        MemoryScope::Project => "project",
        MemoryScope::Private => "private",
    });
    let rows = sqlx::query(
        r#"SELECT * FROM (
             SELECT m.id AS "id", m.kind AS "kind", m.scope AS "scope", m.text AS "text",
                    m.issue_id, p.key || '-' || i.number AS "issue_key",
                    i.summary AS "issue_summary", m.pinned AS "pinned",
                    m.author_id AS "author_id", a.display_name AS "author_name",
                    m.created_at AS "created_at", m.updated_at AS "updated_at",
                    m.retired_at AS "retired_at",
                    (SELECT COALESCE(sum(u.a * u.b), 0.0)
                       FROM unnest(m.embedding, $3::real[]) AS u(a, b)) AS sim
               FROM memory m
               JOIN app_user a ON a.id = m.author_id
               LEFT JOIN issue i ON i.id = m.issue_id AND i.project_id = m.project_id
               LEFT JOIN project p ON p.id = i.project_id
              WHERE m.project_id = $1 AND m.retired_at IS NULL
                AND (m.scope = 'project' OR m.author_id = $2)
                AND ($4::text IS NULL OR m.kind = $4)
                AND ($5::text IS NULL OR m.scope = $5)
                AND cardinality(m.embedding) = cardinality($3)
           ) closest
           WHERE closest.sim >= $6
           ORDER BY closest.sim DESC
           LIMIT $7"#,
    )
    .bind(project_id)
    .bind(user_id)
    .bind(query)
    .bind(kind_text)
    .bind(scope_text)
    .bind(threshold)
    .bind(limit)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .iter()
        .map(|row| {
            (
                Found {
                    id: row.get("id"),
                    kind: row.get("kind"),
                    scope: row.get("scope"),
                    text: row.get("text"),
                    issue_id: row.get("issue_id"),
                    issue_key: row.get("issue_key"),
                    issue_summary: row.get("issue_summary"),
                    pinned: row.get("pinned"),
                    author_id: row.get("author_id"),
                    author_name: row.get("author_name"),
                    created_at: row.get("created_at"),
                    updated_at: row.get("updated_at"),
                    retired_at: row.get("retired_at"),
                },
                row.get("sim"),
            )
        })
        .collect())
}

/// D45: the private memories of a person leaving go; shared ones stay, under the erased account.
pub async fn delete_private_of(conn: &mut PgConnection, user_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "DELETE FROM memory WHERE author_id = $1 AND scope = 'private'",
        user_id
    )
    .execute(&mut *conn)
    .await?;
    Ok(())
}
