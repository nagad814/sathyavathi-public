use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

/// What a document is for. Plans and ADRs get starter templates (D70).
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[cfg_attr(
    feature = "sqlx",
    derive(sqlx::Encode, sqlx::Decode),
    sqlx(rename_all = "snake_case")
)]
#[serde(rename_all = "snake_case")]
pub enum DocumentKind {
    /// A plan: goals, scope, milestones and how it will be checked.
    Plan,
    /// An architecture decision record: context, decision, consequences.
    Adr,
    /// Meeting notes: agenda, notes, decisions and dated action items.
    Meeting,
    /// Any other project document.
    #[default]
    Document,
}

/// Where a document is in its life (D70). ADRs walk draft → proposed → accepted, then
/// deprecated or superseded when a newer decision replaces them.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[cfg_attr(
    feature = "sqlx",
    derive(sqlx::Encode, sqlx::Decode),
    sqlx(rename_all = "snake_case")
)]
#[serde(rename_all = "snake_case")]
pub enum DocumentStatus {
    /// Being written; the default for a new document.
    #[default]
    Draft,
    Proposed,
    Accepted,
    Deprecated,
    Superseded,
    Archived,
}

/// A document in a listing: everything but the body, which only the detail carries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct DocumentSummary {
    pub id: i64,
    pub kind: DocumentKind,
    pub status: DocumentStatus,
    pub title: String,
    /// The start of the body as plain text, for previews and agent context.
    pub excerpt: String,
    /// A short emoji the author picked, when any.
    pub icon: Option<String>,
    pub labels: Vec<String>,
    /// The parent document it nests under, when any.
    pub parent_id: Option<i64>,
    pub parent_title: Option<String>,
    /// The issue/epic it is about, as `WEB-12`.
    pub issue_key: Option<String>,
    pub issue_summary: Option<String>,
    /// The sprint it plans or records, when any.
    pub sprint_id: Option<i64>,
    pub sprint_name: Option<String>,
    /// The older decision this one replaces (ADRs), when any.
    pub supersedes_id: Option<i64>,
    pub supersedes_title: Option<String>,
    /// The newest document that supersedes this one, when any.
    pub superseded_by_id: Option<i64>,
    pub superseded_by_title: Option<String>,
    /// Kept first in the project context.
    pub pinned: bool,
    /// The date this document is about: a meeting's date, a plan's target, when any.
    pub date: Option<NaiveDate>,
    pub author_id: i64,
    pub author_name: String,
    pub updated_by_id: Option<i64>,
    pub updated_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// How many saved versions exist, the live one included (D70).
    pub version: i64,
}

/// One document in full, with the documents nested under it (D70).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct Document {
    #[serde(flatten)]
    pub summary: DocumentSummary,
    /// CommonMark + GFM Markdown; a single newline is a line break; mentions are `[@Name](mention:<user_id>)`.
    pub body: String,
    /// Direct children, newest first.
    #[serde(default)]
    pub children: Vec<DocumentSummary>,
    /// The checklist lines of the body as action items, each with its live ticket when it
    /// has been converted to one (D71).
    #[serde(default)]
    pub items: Vec<DocumentItem>,
}

#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateDocument {
    pub title: String,
    /// CommonMark + GFM Markdown. Left blank, a plan or ADR starts from its template (D70).
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub kind: DocumentKind,
    #[serde(default)]
    pub status: DocumentStatus,
    /// A short emoji, when the author picked one.
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
    /// Id of the document this one nests under; only a document of this project.
    #[serde(default)]
    pub parent_id: Option<i64>,
    /// The issue it is about, like `WEB-12`; only an issue of this project.
    #[serde(default)]
    pub issue: Option<String>,
    /// The sprint it plans or records; only a sprint of this project.
    #[serde(default)]
    pub sprint_id: Option<i64>,
    /// The older document this one replaces; only a document of this project. It is marked
    /// `superseded` in the same step.
    #[serde(default)]
    pub supersedes_id: Option<i64>,
    /// Keep it first in the project context.
    #[serde(default)]
    pub pinned: bool,
    /// The date this document is about (a meeting date, a plan target); `YYYY-MM-DD`.
    #[serde(default)]
    pub date: Option<NaiveDate>,
}

/// Absent fields stay as they are; `null` clears a nullable field.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateDocument {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// CommonMark + GFM Markdown; a single newline is a line break; mentions are `[@Name](mention:<user_id>)`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<DocumentKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<DocumentStatus>,
    #[serde(
        default,
        deserialize_with = "crate::nullable_field",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<String>)]
    #[cfg_attr(feature = "schemars", schemars(with = "Option<String>"))]
    pub icon: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable_field",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<i64>)]
    #[cfg_attr(feature = "schemars", schemars(with = "Option<i64>"))]
    pub parent_id: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable_field",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<String>)]
    #[cfg_attr(feature = "schemars", schemars(with = "Option<String>"))]
    pub issue: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable_field",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<i64>)]
    #[cfg_attr(feature = "schemars", schemars(with = "Option<i64>"))]
    pub sprint_id: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable_field",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<i64>)]
    #[cfg_attr(feature = "schemars", schemars(with = "Option<i64>"))]
    pub supersedes_id: Option<Option<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
    /// The document's date; `null` for none.
    #[serde(
        default,
        deserialize_with = "crate::nullable_field",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<String>)]
    #[cfg_attr(feature = "schemars", schemars(with = "Option<String>"))]
    pub date: Option<Option<NaiveDate>>,
}

/// Which documents a listing returns (D70).
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DocumentFilter {
    /// Title or body text to find documents by, ignoring case. With `q` the page holds the
    /// matches (title first), at most 50, and has no next page.
    #[serde(default)]
    pub q: Option<String>,
    /// Only this kind; every kind when absent.
    #[serde(default)]
    #[param(inline)]
    pub kind: Option<DocumentKind>,
    /// Only this status; every status when absent.
    #[serde(default)]
    #[param(inline)]
    pub status: Option<DocumentStatus>,
    /// Only this label.
    #[serde(default)]
    pub label: Option<String>,
    /// Only documents about this issue, by its number.
    #[serde(default)]
    pub issue: Option<i64>,
    /// Only documents for this sprint.
    #[serde(default)]
    pub sprint_id: Option<i64>,
    /// Only documents nested under this document.
    #[serde(default)]
    pub parent_id: Option<i64>,
    /// Only top-level documents (no parent).
    #[serde(default)]
    pub top_level: bool,
    /// Only pinned documents.
    #[serde(default)]
    pub pinned: bool,
}

/// One saved version of a document, without its body (D70).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct RevisionSummary {
    pub id: i64,
    pub title: String,
    pub editor_id: i64,
    pub editor_name: String,
    pub created_at: DateTime<Utc>,
}

/// One saved version of a document in full (D70).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct Revision {
    #[serde(flatten)]
    pub summary: RevisionSummary,
    pub kind: DocumentKind,
    pub status: DocumentStatus,
    /// CommonMark + GFM Markdown, as it was saved.
    pub body: String,
}

/// Why a document is in a context (D70).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DocumentContextReason {
    /// Pinned: it comes first for every task.
    Pinned,
    /// About the issue asked for.
    Issue,
    /// For the sprint the issue sits in, or about an issue linked to it.
    Sprint,
    /// Holds the words asked for.
    Match,
    /// Among the newest accepted documents.
    Recent,
}

/// A document in a context: its summary and why it is there (D70).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ContextDocument {
    #[serde(flatten)]
    pub document: DocumentSummary,
    pub reason: DocumentContextReason,
}

/// One checklist line of a document body, as an action item (D71). The line's own text is
/// the item: `- [ ] Chase the invoice · due 2026-12-20` carries title `Chase the invoice`
/// and that due date; a trailing `(WEB-12)` links the ticket, converted or written by hand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct DocumentItem {
    pub id: i64,
    pub document_id: i64,
    pub document_title: String,
    pub document_kind: DocumentKind,
    /// The line's text without its due date or ticket link.
    pub title: String,
    /// The checkbox state in the body.
    pub done: bool,
    /// The due date the line carries, when any; `YYYY-MM-DD`.
    pub due_date: Option<NaiveDate>,
    /// The ticket this item became, or was linked to, when any — with its live status, so a
    /// ticket's movement shows in the document that spawned it (D71).
    pub issue_id: Option<i64>,
    pub issue_key: Option<String>,
    pub issue_summary: Option<String>,
    pub issue_status_name: Option<String>,
    pub issue_status_category: Option<crate::boards::StatusCategory>,
    pub issue_assignee_name: Option<String>,
    /// Whether the linked ticket sits in a done status.
    pub issue_done: bool,
    /// The line's place among the body's checklist lines.
    pub position: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Which action items a listing returns (D71).
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DocumentItemFilter {
    /// Only items of this document.
    #[serde(default)]
    pub document_id: Option<i64>,
    /// Only open items: not checked in the body and, when linked, not in a done status.
    #[serde(default)]
    pub open: bool,
    /// Only open items whose due date is past.
    #[serde(default)]
    pub overdue: bool,
    /// Only items linked to this issue, by its number.
    #[serde(default)]
    pub issue: Option<i64>,
}

/// What a converted action item becomes (D71). Everything is optional: the item's title and
/// due date are the defaults a bare conversion uses.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConvertDocumentItem {
    #[serde(default)]
    pub issue_type: crate::issues::IssueType,
    #[serde(default)]
    pub priority: crate::issues::Priority,
    /// The ticket's assignee, by user id.
    #[serde(default)]
    pub assignee_id: Option<i64>,
    #[serde(default)]
    pub points: Option<f64>,
}

impl DocumentKind {
    pub fn label(self) -> &'static str {
        match self {
            DocumentKind::Plan => "Plan",
            DocumentKind::Adr => "ADR",
            DocumentKind::Meeting => "Meeting",
            DocumentKind::Document => "Document",
        }
    }
}

impl DocumentStatus {
    pub fn label(self) -> &'static str {
        match self {
            DocumentStatus::Draft => "Draft",
            DocumentStatus::Proposed => "Proposed",
            DocumentStatus::Accepted => "Accepted",
            DocumentStatus::Deprecated => "Deprecated",
            DocumentStatus::Superseded => "Superseded",
            DocumentStatus::Archived => "Archived",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DocumentKind, DocumentStatus};

    #[test]
    fn every_kind_and_status_has_a_label() {
        let kinds = [
            DocumentKind::Plan,
            DocumentKind::Adr,
            DocumentKind::Meeting,
            DocumentKind::Document,
        ]
        .map(DocumentKind::label);
        assert_eq!(kinds, ["Plan", "ADR", "Meeting", "Document"]);
        let statuses = [
            DocumentStatus::Draft,
            DocumentStatus::Proposed,
            DocumentStatus::Accepted,
            DocumentStatus::Deprecated,
            DocumentStatus::Superseded,
            DocumentStatus::Archived,
        ]
        .map(DocumentStatus::label);
        assert_eq!(
            statuses,
            [
                "Draft",
                "Proposed",
                "Accepted",
                "Deprecated",
                "Superseded",
                "Archived"
            ]
        );
    }
}
