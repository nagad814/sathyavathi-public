use santi_types::memory::{
    ContextMemory, ContextReason, Memory, MemoryFilter, MemoryKind, MemoryScope, MemoryState,
};
use santi_types::projects::MemberRole;

use crate::error::{AppError, reject_nul};
use crate::issues::domain::like_pattern;

pub const MAX_TEXT: usize = 2000;
/// The words a search matches at once; the rest of the text is left out.
pub const MAX_TERMS: usize = 4;
/// A context carries at most this many characters of memory text, about 3,000 tokens; the first
/// memory is kept whatever its length.
pub const MAX_CONTEXT_CHARS: usize = 12_000;
const DEFAULT_TOP: i64 = 20;
const MAX_TOP: i64 = 50;

/// Function words a search leaves out, in English, Spanish and Portuguese, so that a question
/// finds what it is about: "how do we deploy on Fridays" looks for `deploy` and `Fridays`. Words
/// of negation stay: "never deploy" and "deploy" are not the same memory.
const STOP_WORDS: &[&str] = &[
    "a", "about", "all", "an", "and", "any", "ao", "as", "be", "been", "but", "by", "can", "como",
    "da", "das", "de", "del", "do", "does", "dos", "e", "el", "em", "en", "for", "from", "how",
    "i", "if", "in", "is", "it", "its", "la", "las", "los", "mais", "mas", "more", "my", "o", "of",
    "on", "or", "os", "other", "para", "por", "que", "se", "should", "so", "some", "su", "sua",
    "than", "the", "their", "them", "then", "this", "to", "um", "uma", "was", "we", "were", "what",
    "when", "where", "which", "who", "why", "will", "with", "y", "you", "your",
];

pub fn check_text(text: &str) -> Result<String, AppError> {
    reject_nul("text", text)?;
    let text = text.trim();
    if text.is_empty() || text.chars().count() > MAX_TEXT {
        return Err(AppError::invalid("text", "must have 1 to 2000 characters"));
    }
    Ok(text.to_string())
}

/// D64: how many ranked memories a search or a context returns.
pub fn top_limit(limit: Option<i64>) -> Result<i64, AppError> {
    let limit = limit.unwrap_or(DEFAULT_TOP);
    if !(1..=MAX_TOP).contains(&limit) {
        return Err(AppError::invalid("limit", "must be between 1 and 50"));
    }
    Ok(limit)
}

/// The part of a word worth matching: a plural or tense ending is dropped (`Fridays` → `Friday`,
/// `deploying` → `deploy`), so that a question finds the text whatever form its words take. The
/// stem is always the start of the word, so nothing that held the word is lost.
fn stem(word: &str) -> &str {
    if !word.is_ascii() {
        return word;
    }
    for (ending, shortest) in [("ies", 5), ("es", 4), ("ing", 5), ("s", 4), ("ed", 4)] {
        if word.len() >= shortest && word.ends_with(ending) && !word.ends_with("ss") {
            return &word[..word.len() - ending.len()];
        }
    }
    word
}

/// A search's text as the queries bind it: the phrase, to rank by, and up to four words, each
/// matched anywhere in the text, so the trigram index serves every one of them (SAN-214).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Terms {
    pub phrase: Option<String>,
    pub words: [Option<String>; MAX_TERMS],
}

pub fn terms(text: &str) -> Result<Terms, AppError> {
    reject_nul("q", text)?;
    let text = text.trim();
    if text.chars().count() > MAX_TEXT {
        return Err(AppError::invalid("q", "must have at most 2000 characters"));
    }
    let mut words: [Option<String>; MAX_TERMS] = Default::default();
    let content = text
        .split_whitespace()
        .map(|word| word.trim_matches(|letter: char| !letter.is_alphanumeric()))
        .filter(|word| !word.is_empty() && !STOP_WORDS.contains(&word.to_lowercase().as_str()));
    for (slot, word) in words.iter_mut().zip(content) {
        *slot = like_pattern(Some(stem(word)));
    }
    Ok(Terms {
        phrase: like_pattern(Some(text)),
        words,
    })
}

/// Which memories a filter keeps, in the shape the queries bind.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Selection {
    pub kind: Option<MemoryKind>,
    pub issue: Option<i64>,
    pub scope: Option<MemoryScope>,
    pub current: bool,
    pub retired: bool,
}

pub fn select(filter: &MemoryFilter) -> Selection {
    let (current, retired) = match filter.state {
        MemoryState::Current => (true, false),
        MemoryState::Retired => (false, true),
        MemoryState::All => (true, true),
    };
    Selection {
        kind: filter.kind,
        issue: filter.issue,
        scope: filter.scope,
        current,
        retired,
    }
}

/// D64: the author, or an admin for a memory shared with the project. A private memory reaches
/// only its author, who for any other reader is a 404 before this is asked.
pub fn check_edit(role: MemberRole, user_id: i64, author_id: i64) -> Result<(), AppError> {
    if role != MemberRole::Admin && user_id != author_id {
        return Err(AppError::Forbidden);
    }
    Ok(())
}

pub fn already_retired() -> AppError {
    AppError::conflict(
        "memory-retired",
        "This memory was already replaced or retired.",
    )
}

pub fn same_text() -> AppError {
    AppError::conflict(
        "memory-exists",
        "Another current memory here has this text.",
    )
}

/// D64: each memory once, in the order fetched; one picked twice keeps its first place. The
/// list stops at `limit` memories or at the character budget, whichever comes first.
pub fn assemble(limit: i64, fetched: Vec<(Memory, ContextReason)>) -> Vec<ContextMemory> {
    let mut memories: Vec<ContextMemory> = Vec::with_capacity(fetched.len());
    let mut chars = 0_usize;
    for (memory, reason) in fetched {
        if memories.len() == limit as usize
            || (chars + memory.text.chars().count() > MAX_CONTEXT_CHARS && !memories.is_empty())
        {
            break;
        }
        if memories.iter().any(|kept| kept.memory.id == memory.id) {
            continue;
        }
        chars += memory.text.chars().count();
        memories.push(ContextMemory { memory, reason });
    }
    memories
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(len: usize) -> String {
        "é".repeat(len)
    }

    fn memory(id: i64) -> Memory {
        Memory {
            id,
            kind: MemoryKind::Fact,
            scope: MemoryScope::Project,
            text: format!("memory {id}"),
            issue_key: None,
            issue_summary: None,
            pinned: false,
            author_id: 1,
            author_name: "Ana".into(),
            created_at: "2026-12-14T10:00:00Z".parse().unwrap(),
            updated_at: "2026-12-14T10:00:00Z".parse().unwrap(),
            retired_at: None,
        }
    }

    #[test]
    fn memory_text_is_trimmed_and_has_1_to_2000_characters() {
        assert_eq!(check_text("  ships Fridays  ").unwrap(), "ships Fridays");
        assert_eq!(check_text(&text(2000)).unwrap().chars().count(), 2000);
        for refused in ["", "   ", "\n\t", &text(2001), "two\0lines"] {
            let problem = check_text(refused).unwrap_err().to_problem();
            assert_eq!(problem.status, 422, "{refused:?}");
            assert_eq!(problem.errors[0].field, "text");
        }
    }

    #[test]
    fn ranked_reads_return_1_to_50_memories_20_unless_given() {
        assert_eq!(top_limit(None).unwrap(), 20);
        assert_eq!(top_limit(Some(50)).unwrap(), 50);
        for refused in [0, 51, -1] {
            assert_eq!(
                top_limit(Some(refused)),
                Err(AppError::invalid("limit", "must be between 1 and 50"))
            );
        }
    }

    #[test]
    fn a_search_binds_its_phrase_and_up_to_four_escaped_words() {
        let found = terms("  How do we deploy  50%_off  on  Fridays?  ").unwrap();
        assert_eq!(
            found.phrase.as_deref(),
            Some("%How do we deploy  50\\%\\_off  on  Fridays?%")
        );
        assert_eq!(
            found.words,
            [
                Some("%deploy%".into()),
                Some("%50\\%\\_off%".into()),
                Some("%Friday%".into()),
                None,
            ]
        );
        for (word, expected) in [
            ("Fridays", "Friday"),
            ("deploying", "deploy"),
            ("deployed", "deploy"),
            ("sprints", "sprint"),
            ("categories", "categor"),
            ("dress", "dress"),
            ("king", "king"),
            ("red", "red"),
            ("SÃO", "SÃO"),
        ] {
            assert_eq!(stem(word), expected, "{word}");
        }
        let spanish = terms("  ¿Dónde   está   el   despliegue?  ").unwrap();
        assert_eq!(
            spanish.words,
            [
                Some("%Dónde%".into()),
                Some("%está%".into()),
                Some("%despliegue%".into()),
                None
            ]
        );
        let blank = terms("").unwrap();
        assert_eq!(blank, Terms::default());
        let problem = terms(&text(2001)).unwrap_err().to_problem();
        assert_eq!(problem.errors[0].field, "q");
        assert_eq!(terms("a\0b").unwrap_err().to_problem().status, 422);
    }

    #[test]
    fn a_filter_selects_current_retired_or_both() {
        let mut filter = MemoryFilter {
            q: None,
            kind: Some(MemoryKind::Decision),
            issue: Some(3),
            scope: Some(MemoryScope::Private),
            state: MemoryState::Current,
        };
        assert_eq!(
            select(&filter),
            Selection {
                kind: Some(MemoryKind::Decision),
                issue: Some(3),
                scope: Some(MemoryScope::Private),
                current: true,
                retired: false,
            }
        );
        filter.state = MemoryState::Retired;
        let retired = select(&filter);
        assert!(retired.retired && !retired.current);
        filter.state = MemoryState::All;
        let both = select(&filter);
        assert!(both.current && both.retired);
    }

    #[test]
    fn the_author_or_an_admin_may_change_a_shared_memory() {
        assert!(check_edit(MemberRole::Member, 7, 7).is_ok());
        assert!(check_edit(MemberRole::Admin, 7, 8).is_ok());
        assert_eq!(
            check_edit(MemberRole::Member, 7, 8),
            Err(AppError::Forbidden)
        );
        assert_eq!(
            already_retired().to_problem().problem_type,
            "urn:santi:error:memory-retired"
        );
        assert_eq!(
            same_text().to_problem().problem_type,
            "urn:santi:error:memory-exists"
        );
    }

    #[test]
    fn a_context_keeps_each_memory_once_in_its_first_place_and_stops_at_the_limit() {
        let fetched = vec![
            (memory(1), ContextReason::Pinned),
            (memory(2), ContextReason::Issue),
            (memory(1), ContextReason::Recent),
            (memory(3), ContextReason::Linked),
        ];
        let kept: Vec<(i64, ContextReason)> = assemble(10, fetched.clone())
            .into_iter()
            .map(|item| (item.memory.id, item.reason))
            .collect();
        assert_eq!(
            kept,
            [
                (1, ContextReason::Pinned),
                (2, ContextReason::Issue),
                (3, ContextReason::Linked),
            ]
        );
        assert_eq!(assemble(2, fetched).len(), 2);
        assert!(assemble(5, Vec::new()).is_empty());
    }

    #[test]
    fn a_context_stops_at_its_character_budget_but_keeps_a_first_memory_of_any_length() {
        let long = |id: i64| {
            (
                Memory {
                    text: text(6_000),
                    ..memory(id)
                },
                ContextReason::Pinned,
            )
        };
        let kept = assemble(10, vec![long(1), long(2), long(3)]);
        assert_eq!(kept.len(), 2);
        let alone = assemble(10, vec![long(1)]);
        assert_eq!(alone[0].memory.text.chars().count(), 6_000);
    }
}
