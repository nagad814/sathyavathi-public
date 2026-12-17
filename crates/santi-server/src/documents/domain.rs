use chrono::NaiveDate;
use santi_types::documents::{DocumentFilter, DocumentKind, DocumentStatus};

use crate::error::{AppError, reject_nul};
use crate::issues::domain::{like_pattern, normalize_labels};

pub const MAX_TITLE: usize = 200;
/// The same cap as issue descriptions (D50), so the rich editor holds a whole document.
pub const MAX_BODY: usize = 65_536;
pub const MAX_QUERY: usize = 500;
/// How deep documents nest under one another.
pub const MAX_DEPTH: usize = 10;
/// Characters of body a summary carries as its excerpt.
pub const EXCERPT_CHARS: usize = 280;
const DEFAULT_TOP: i64 = 20;
const MAX_TOP: i64 = 50;

pub fn check_title(title: &str) -> Result<String, AppError> {
    reject_nul("title", title)?;
    let title = title.trim();
    if title.is_empty() || title.chars().count() > MAX_TITLE {
        return Err(AppError::invalid("title", "must have 1 to 200 characters"));
    }
    Ok(title.to_string())
}

pub fn check_body(body: &str) -> Result<String, AppError> {
    reject_nul("body", body)?;
    if body.chars().count() > MAX_BODY {
        return Err(AppError::invalid(
            "body",
            "must have at most 65536 characters",
        ));
    }
    Ok(body.to_string())
}

/// An icon is a short emoji; blank means none.
pub fn check_icon(icon: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(icon) = icon else {
        return Ok(None);
    };
    reject_nul("icon", icon)?;
    let icon = icon.trim();
    if icon.is_empty() {
        return Ok(None);
    }
    if icon.chars().count() > 16 {
        return Err(AppError::invalid("icon", "must be a short emoji"));
    }
    Ok(Some(icon.to_string()))
}

pub fn check_labels(labels: Vec<String>) -> Result<Vec<String>, AppError> {
    normalize_labels(labels)
}

/// D70: how many ranked documents a search returns.
pub fn top_limit(limit: Option<i64>) -> Result<i64, AppError> {
    let limit = limit.unwrap_or(DEFAULT_TOP);
    if !(1..=MAX_TOP).contains(&limit) {
        return Err(AppError::invalid("limit", "must be between 1 and 50"));
    }
    Ok(limit)
}

/// A search's text as the queries bind it.
pub fn query_pattern(text: &str) -> Result<Option<String>, AppError> {
    reject_nul("q", text)?;
    if text.chars().count() > MAX_QUERY {
        return Err(AppError::invalid("q", "must have at most 500 characters"));
    }
    Ok(like_pattern(Some(text)))
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Selection {
    pub kind: Option<DocumentKind>,
    pub status: Option<DocumentStatus>,
    pub label: Option<String>,
    pub issue: Option<i64>,
    pub sprint_id: Option<i64>,
    pub parent_id: Option<i64>,
    pub top_level: bool,
    pub pinned: bool,
}

pub fn select(filter: &DocumentFilter) -> Selection {
    Selection {
        kind: filter.kind,
        status: filter.status,
        label: filter.label.clone(),
        issue: filter.issue,
        sprint_id: filter.sprint_id,
        parent_id: filter.parent_id,
        top_level: filter.top_level,
        pinned: filter.pinned,
    }
}

pub fn cycle() -> AppError {
    AppError::conflict(
        "document-cycle",
        "A document cannot nest under, or supersede, itself or one of its own descendants.",
    )
}

pub fn too_deep() -> AppError {
    AppError::invalid("parent_id", "documents nest at most 10 levels deep")
}

/// D70: the parent chain of a new parent (nearest first) already holds the document itself,
/// or runs past the depth cap.
pub fn chain_refuses(chain: &[i64], own_id: Option<i64>) -> Result<(), AppError> {
    if own_id.is_some_and(|own| chain.contains(&own)) {
        return Err(cycle());
    }
    if chain.len() > MAX_DEPTH {
        return Err(too_deep());
    }
    Ok(())
}

/// D70: the start of a body as plain text: Markdown markers dropped, one line, cut short.
pub fn excerpt(body: &str) -> String {
    let mut text = String::with_capacity(EXCERPT_CHARS + 1);
    for line in body.lines() {
        let line = line
            .trim()
            .trim_start_matches('#')
            .trim_start_matches('>')
            .trim_start_matches('-')
            .trim_start_matches('*')
            .trim_matches(|c: char| c == '`' || c == '|')
            .trim();
        if line.is_empty() {
            continue;
        }
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&line.replace(['*', '`', '[', ']'], ""));
        if text.chars().count() >= EXCERPT_CHARS {
            break;
        }
    }
    let collapsed: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.chars().take(EXCERPT_CHARS).collect()
}

/// D70: a blank ADR starts from the record's shape, so the decision has a place for its context.
pub fn adr_template() -> &'static str {
    "## Context\n\nWhat forces are at play, and what problem needs a decision?\n\n## Decision\n\nWhat we decided, stated so it can be followed.\n\n## Consequences\n\nWhat becomes easier, what becomes harder, and what to watch.\n"
}

/// D70: a blank plan starts from the shape a plan is checked against.
pub fn plan_template() -> &'static str {
    "## Goal\n\nWhat will be true when this plan is done?\n\n## Scope\n\n- In:\n- Out:\n\n## Milestones\n\n- [ ] \n\n## How we will know\n\nThe conditions that say the plan worked.\n\n## Risks and open questions\n\n- \n"
}

/// D70: the body a new document is saved with; a blank plan or ADR gets its template.
pub fn body_for(kind: DocumentKind, body: &str) -> String {
    if !body.trim().is_empty() {
        return body.to_string();
    }
    match kind {
        DocumentKind::Adr => adr_template().to_string(),
        DocumentKind::Plan => plan_template().to_string(),
        DocumentKind::Meeting => meeting_template().to_string(),
        DocumentKind::Document => String::new(),
    }
}

/// D71: a blank meeting's notes start with its date, who was there and where the follow-ups go.
/// The checklist hint is the syntax action items are parsed from.
pub fn meeting_template() -> &'static str {
    "## Agenda\n\n- \n\n## Notes\n\n## Decisions\n\n- \n\n## Action items\n\n- [ ]  · due 2026-12-20\n\nWrite each follow-up as a checklist line with its date, e.g. `- [ ] Send the summary · due 2026-12-20`. Convert a line to a ticket from the action items panel, and its key is written back here.\n\n## Parking lot\n\n- \n"
}

/// One checklist line of a body, as action items are parsed from it (D71).
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedItem {
    pub title: String,
    pub done: bool,
    pub due_date: Option<NaiveDate>,
    /// The ticket key the line ends with, in parentheses, when any.
    pub ticket_ref: Option<String>,
}

/// The `YYYY-MM-DD` at byte `start` of `text`, when the ten bytes there are a real date.
fn date_at(text: &str, start: usize) -> Option<(usize, NaiveDate)> {
    let bytes = text.as_bytes();
    let slice = bytes.get(start..start + 10)?;
    let digit = |at: usize| slice.get(at).is_some_and(|byte| byte.is_ascii_digit());
    if !(0..4).all(digit)
        || slice.get(4) != Some(&b'-')
        || !digit(5)
        || !digit(6)
        || slice.get(7) != Some(&b'-')
        || !digit(8)
        || !digit(9)
    {
        return None;
    }
    let parsed = std::str::from_utf8(slice).ok()?;
    let date = NaiveDate::parse_from_str(parsed, "%Y-%m-%d").ok()?;
    Some((start + 10, date))
}

/// Where a due date starts in its line: the date itself, walked back over the marker that
/// introduced it (`due`, `due by`, a middle dot, a dash, an opening parenthesis).
fn due_start(text: &str, date_start: usize) -> usize {
    let before = text[..date_start].trim_end();
    let lower = before.to_lowercase();
    for marker in ["due by", "due:", "due", "by", "·", "-", "—", "("] {
        if lower.ends_with(marker) {
            return before.len() - marker.len();
        }
    }
    date_start
}

fn is_ticket_key(text: &str) -> bool {
    match text.split_once('-') {
        Some((letters, digits)) => {
            !letters.is_empty()
                && letters
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                && !digits.is_empty()
                && digits.chars().all(|c| c.is_ascii_digit())
        }
        None => false,
    }
}

/// D71: the checklist lines of a body (`- [ ] …`, `- [x] …`) as action items. A trailing
/// `(KEY-12)` is the ticket link and a trailing date — `due 2026-12-20`, `· 2026-12-20` or a
/// bare date at the line's end — is the due date; both leave the title.
pub fn parse_action_items(body: &str) -> Vec<ParsedItem> {
    let mut items = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim_start();
        let Some(rest) = trimmed
            .strip_prefix("- [")
            .or_else(|| trimmed.strip_prefix("* ["))
        else {
            continue;
        };
        let Some(&mark) = rest.as_bytes().first() else {
            continue;
        };
        let mark = mark as char;
        let text = &rest[1..];
        if !matches!(mark, ' ' | 'x' | 'X') || !text.starts_with("] ") {
            continue;
        }
        let mut title = text[2..].trim().to_string();
        let mut ticket_ref = None;
        if let Some(open) = title.rfind('(')
            && title.ends_with(')')
        {
            let inside = &title[open + 1..title.len() - 1];
            if is_ticket_key(inside) {
                ticket_ref = Some(inside.to_string());
                title = title[..open].trim_end().to_string();
            }
        }
        let mut due_date = None;
        let mut at = 0;
        while at + 10 <= title.len() {
            if let Some((end, date)) = date_at(&title, at) {
                let start = due_start(&title, at);
                let marked = start < at;
                let trailing = title[end..].trim().trim_matches(['.', ',', ';']).is_empty();
                if marked || trailing {
                    due_date = Some(date);
                    title = title[..start].to_string();
                    break;
                }
                at = end;
            } else {
                at += 1;
                while at < title.len() && !title.is_char_boundary(at) {
                    at += 1;
                }
            }
        }
        let title = title
            .trim_end_matches(|c: char| {
                c.is_whitespace() || matches!(c, '·' | '-' | '—' | '(' | ':' | ',')
            })
            .trim()
            .chars()
            .take(500)
            .collect::<String>();
        if title.is_empty() {
            continue;
        }
        items.push(ParsedItem {
            title,
            done: mark != ' ',
            due_date,
            ticket_ref,
        });
    }
    items
}

/// D71: the body with the ticket key written back onto the checklist line at `position`
/// (the position among checklist lines), which is how a conversion records itself in the
/// document the reader sees.
pub fn link_item_line(body: &str, position: i64, key: &str) -> String {
    let mut seen: i64 = -1;
    body.lines()
        .map(|line| {
            let trimmed = line.trim_start();
            let checklist =
                (trimmed.starts_with("- [") || trimmed.starts_with("* [")) && trimmed.len() > 3;
            if checklist {
                seen += 1;
            }
            if checklist && seen == position {
                format!("{} ({key})", line.trim_end())
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// How two titles are told apart when a saved body is matched back to its items (D71):
/// case and spacing do not make a new follow-up.
pub fn item_key(title: &str) -> String {
    title
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repeated(len: usize) -> String {
        "é".repeat(len)
    }

    #[test]
    fn title_and_body_have_their_limits() {
        assert_eq!(check_title("  The plan  ").unwrap(), "The plan");
        assert_eq!(check_title(&repeated(200)).unwrap().chars().count(), 200);
        for refused in ["", "  ", &repeated(201), "a\0b"] {
            let problem = check_title(refused).unwrap_err().to_problem();
            assert_eq!(problem.status, 422, "{refused:?}");
            assert_eq!(problem.errors[0].field, "title");
        }
        assert_eq!(
            check_body(&repeated(MAX_BODY)).unwrap().chars().count(),
            MAX_BODY
        );
        let problem = check_body(&repeated(MAX_BODY + 1))
            .unwrap_err()
            .to_problem();
        assert_eq!(problem.errors[0].field, "body");
        assert_eq!(check_body("a\0b").unwrap_err().to_problem().status, 422);
    }

    #[test]
    fn an_icon_is_a_short_emoji_or_none() {
        assert_eq!(check_icon(None).unwrap(), None);
        assert_eq!(check_icon(Some("")).unwrap(), None);
        assert_eq!(check_icon(Some("  📋  ")).unwrap(), Some("📋".into()));
        assert_eq!(
            check_icon(Some(&repeated(17)))
                .unwrap_err()
                .to_problem()
                .errors[0]
                .field,
            "icon"
        );
    }

    #[test]
    fn a_chain_holding_the_document_itself_is_a_cycle() {
        assert!(chain_refuses(&[2, 3], Some(1)).is_ok());
        assert_eq!(chain_refuses(&[2, 1], Some(1)).unwrap_err(), cycle());
        assert!(chain_refuses(&[2, 1], None).is_ok());
        let deep: Vec<i64> = (0..11).collect();
        assert_eq!(chain_refuses(&deep, Some(99)).unwrap_err(), too_deep());
    }

    #[test]
    fn an_excerpt_drops_markdown_and_stays_short() {
        assert_eq!(
            excerpt("# Heading\n\nSome **bold** text\n- a point\n"),
            "Heading Some bold text a point"
        );
        assert_eq!(excerpt(""), "");
        assert_eq!(excerpt(&"word ".repeat(200)).chars().count(), EXCERPT_CHARS);
    }

    #[test]
    fn a_blank_plan_or_adr_starts_from_its_template() {
        assert!(body_for(DocumentKind::Adr, "  ").contains("## Decision"));
        assert!(body_for(DocumentKind::Plan, "").contains("## Milestones"));
        assert_eq!(body_for(DocumentKind::Document, "  "), "");
        assert_eq!(body_for(DocumentKind::Adr, "mine"), "mine");
    }

    #[test]
    fn checklist_lines_become_dated_action_items() {
        let body = "\
# Notes
- [ ] Chase the invoice · due 2026-12-20
- [x] Send the summary (WEB-12)
* [ ] Book the room 2026-12-21
- [ ] Review the 2026 roadmap draft with Ana
- not a task due 2026-12-20
- [ ] 
- [ ] Prepare the demo, due by 2026-12-22 (WEB-9)
";
        let items = parse_action_items(body);
        let shown: Vec<(&str, bool, Option<&str>, Option<&str>)> = items
            .iter()
            .map(|item| {
                (
                    item.title.as_str(),
                    item.done,
                    item.due_date.map(|_| "dated"),
                    item.ticket_ref.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                ("Chase the invoice", false, Some("dated"), None),
                ("Send the summary", true, None, Some("WEB-12")),
                ("Book the room", false, Some("dated"), None),
                ("Review the 2026 roadmap draft with Ana", false, None, None),
                ("Prepare the demo", false, Some("dated"), Some("WEB-9")),
            ]
        );
        assert_eq!(items[0].due_date, NaiveDate::from_ymd_opt(2026, 12, 20));
        assert_eq!(items[4].due_date, NaiveDate::from_ymd_opt(2026, 12, 22));
        assert_eq!(item_key("Chase  THE invoice"), "chase the invoice");
    }

    #[test]
    fn a_search_binds_one_escaped_pattern() {
        assert_eq!(
            query_pattern("  pay  50% ").unwrap().as_deref(),
            Some("%pay  50\\%%")
        );
        assert_eq!(query_pattern("").unwrap(), None);
        assert_eq!(
            query_pattern(&repeated(501))
                .unwrap_err()
                .to_problem()
                .errors[0]
                .field,
            "q"
        );
    }
}
