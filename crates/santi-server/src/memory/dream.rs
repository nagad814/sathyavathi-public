use santi_types::memory::{DreamReport, MemoryScope};
use sqlx::PgPool;

use super::embed::{Provider, cosine};
use super::repo::{self, Embedded};

/// Near-duplicates at or above this cosine are the same statement twice (D69).
const DUPLICATE_SIMILARITY: f32 = 0.88;
/// Most embeddings one dreaming pass fills in; the next pass takes the rest.
const EMBED_BATCH: i64 = 500;

/// Which of a pair of near-duplicates dreaming retires (D69): the unpinned one loses to a
/// pinned one; otherwise the later memory loses and the earlier statement stays.
fn loser_is_earlier(earlier: &Embedded, later: &Embedded) -> bool {
    match (earlier.pinned, later.pinned) {
        (true, false) => false,
        (false, true) => true,
        _ => false,
    }
}

/// The ids dreaming retires from one project's embedded current memories, oldest first:
/// within one scope bucket (shared together; private per author) a pair at or above the
/// duplicate threshold, each memory retired at most once.
pub fn duplicate_losers(rows: &[Embedded]) -> Vec<i64> {
    let mut retired: Vec<i64> = Vec::new();
    let bucket = |row: &Embedded| match row.scope {
        MemoryScope::Project => (0, 0),
        MemoryScope::Private => (1, row.author_id),
    };
    for (index, earlier) in rows.iter().enumerate() {
        if retired.contains(&earlier.id) {
            continue;
        }
        for later in &rows[index + 1..] {
            if retired.contains(&later.id) || bucket(earlier) != bucket(later) {
                continue;
            }
            if cosine(&earlier.embedding, &later.embedding) >= DUPLICATE_SIMILARITY {
                retired.push(if loser_is_earlier(earlier, later) {
                    earlier.id
                } else {
                    later.id
                });
            }
        }
    }
    retired
}

/// D69: one dreaming pass over a project. With a provider, first embed the memories that have
/// no embedding yet; then retire near-duplicates. Without a provider only the duplicate scan
/// runs, over embeddings earlier passes stored. Retired memories stay readable as history.
pub async fn dream(
    pool: &PgPool,
    provider: Option<&Provider>,
    project_id: i64,
    project_key: &str,
) -> Result<DreamReport, sqlx::Error> {
    let mut embedded = 0;
    if let Some(provider) = provider {
        let mut conn = pool.acquire().await?;
        for (id, text) in repo::without_embedding(&mut conn, project_id, EMBED_BATCH).await? {
            match provider.embed(&text).await {
                Ok(vector) => {
                    repo::set_embedding(&mut conn, id, &vector).await?;
                    embedded += 1;
                }
                Err(error) => {
                    tracing::warn!(memory_id = id, "dreaming: embedding failed: {error}");
                }
            }
        }
    }
    let mut conn = pool.acquire().await?;
    let rows = repo::embedded_current(&mut conn, project_id).await?;
    let losers = duplicate_losers(&rows);
    for id in &losers {
        repo::retire(&mut conn, *id).await?;
    }
    Ok(DreamReport {
        project_key: project_key.to_string(),
        embedded,
        retired_duplicates: losers.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::duplicate_losers;
    use crate::memory::repo::Embedded;
    use santi_types::memory::MemoryScope;

    fn row(
        id: i64,
        scope: MemoryScope,
        author_id: i64,
        pinned: bool,
        embedding: Vec<f32>,
    ) -> Embedded {
        Embedded {
            id,
            scope,
            author_id,
            pinned,
            embedding,
        }
    }

    #[test]
    fn the_later_duplicate_retires_and_the_earlier_stays() {
        let rows = vec![
            row(1, MemoryScope::Project, 7, false, vec![1.0, 0.0]),
            row(2, MemoryScope::Project, 8, false, vec![0.999, 0.045]),
            row(3, MemoryScope::Project, 7, false, vec![0.0, 1.0]),
        ];
        assert_eq!(duplicate_losers(&rows), vec![2]);
    }

    #[test]
    fn a_pinned_duplicate_beats_an_earlier_unpinned_one() {
        let rows = vec![
            row(1, MemoryScope::Project, 7, false, vec![1.0, 0.0]),
            row(2, MemoryScope::Project, 7, true, vec![1.0, 0.0]),
        ];
        assert_eq!(duplicate_losers(&rows), vec![1]);
    }

    #[test]
    fn private_memories_only_dedupe_within_their_author() {
        let rows = vec![
            row(1, MemoryScope::Private, 7, false, vec![1.0, 0.0]),
            row(2, MemoryScope::Private, 8, false, vec![1.0, 0.0]),
            row(3, MemoryScope::Private, 7, false, vec![1.0, 0.0]),
        ];
        assert_eq!(duplicate_losers(&rows), vec![3]);
    }
}
