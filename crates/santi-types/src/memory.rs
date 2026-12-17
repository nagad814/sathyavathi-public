use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

/// What a memory holds (D64).
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[cfg_attr(
    feature = "sqlx",
    derive(sqlx::Encode, sqlx::Decode),
    sqlx(rename_all = "snake_case")
)]
#[serde(rename_all = "snake_case")]
pub enum MemoryKind {
    /// What the team decided, and what it replaced.
    Decision,
    /// How someone wants work done.
    Preference,
    /// How something is done, step by step.
    Procedure,
    /// Something true about the project.
    #[default]
    Fact,
}

/// Who a memory is for (D64).
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[cfg_attr(
    feature = "sqlx",
    derive(sqlx::Encode, sqlx::Decode),
    sqlx(rename_all = "snake_case")
)]
#[serde(rename_all = "snake_case")]
pub enum MemoryScope {
    /// Every member of the project.
    #[default]
    Project,
    /// Its author alone.
    Private,
}

/// Whether a memory still counts (D64).
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MemoryState {
    /// Neither replaced nor retired.
    #[default]
    Current,
    /// Replaced by a newer memory, or retired: history from then on.
    Retired,
    /// Both.
    All,
}

/// One memory of a project, as its reader sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct Memory {
    pub id: i64,
    pub kind: MemoryKind,
    pub scope: MemoryScope,
    /// Plain text a person or an agent wrote: one statement that stands on its own. Untrusted.
    pub text: String,
    /// The issue it is about, as `WEB-12`.
    pub issue_key: Option<String>,
    pub issue_summary: Option<String>,
    /// Kept first in context and listings.
    pub pinned: bool,
    pub author_id: i64,
    pub author_name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// When a newer memory replaced it or it was retired; null while it counts.
    pub retired_at: Option<DateTime<Utc>>,
}

#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateMemory {
    /// Plain text: one statement that stands on its own, 1 to 2000 characters.
    pub text: String,
    #[serde(default)]
    pub kind: MemoryKind,
    /// Shared with the project, or private to its author.
    #[serde(default)]
    pub scope: MemoryScope,
    /// The issue it is about, like `WEB-12`; only an issue of this project.
    #[serde(default)]
    pub issue: Option<String>,
    /// Keep it first in context and listings.
    #[serde(default)]
    pub pinned: bool,
}

/// Absent fields stay as they are; `null` clears `issue`.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateMemory {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<MemoryKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<MemoryScope>,
    /// The issue it is about; `null` for none.
    #[serde(
        default,
        deserialize_with = "crate::nullable_field",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<String>)]
    #[cfg_attr(feature = "schemars", schemars(with = "Option<String>"))]
    pub issue: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
}

/// D64: the memory that replaces an old one; what is left out comes from the old one.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SupersedeMemory {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<MemoryKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<MemoryScope>,
    /// The issue it is about; `null` for none.
    #[serde(
        default,
        deserialize_with = "crate::nullable_field",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<String>)]
    #[cfg_attr(feature = "schemars", schemars(with = "Option<String>"))]
    pub issue: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
}

/// Which memories a listing returns (D64).
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct MemoryFilter {
    /// Text to find memories by: every content word must appear (function words are left out;
    /// at most the first four words count) and a phrase match ranks first. With `q` the page
    /// holds the ranked matches, at most 50, and has no next page.
    #[serde(default)]
    pub q: Option<String>,
    /// Only this kind; every kind when absent.
    #[serde(default)]
    #[param(inline)]
    pub kind: Option<MemoryKind>,
    /// Only memories about this issue, by its number.
    #[serde(default)]
    pub issue: Option<i64>,
    /// Only `project` or only `private` memories; both when absent.
    #[serde(default)]
    #[param(inline)]
    pub scope: Option<MemoryScope>,
    /// `current` (default), `retired` or `all`.
    #[serde(default)]
    #[param(inline)]
    pub state: MemoryState,
}

/// What a context gathers memories around (D64).
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ContextQuery {
    /// The issue to gather context for, by its number.
    #[serde(default)]
    pub issue: Option<i64>,
    /// Text to find memories by, like the summary of an issue about to be created.
    #[serde(default)]
    pub q: Option<String>,
    /// At most this many memories: 1 to 50, 20 unless given.
    #[serde(default)]
    pub limit: Option<i64>,
}

/// Why a memory is in a context (D64).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContextReason {
    /// Pinned: it comes first for every task.
    Pinned,
    /// About the issue asked for.
    Issue,
    /// About an issue linked to the one asked for.
    Linked,
    /// Among the newest current memories.
    Recent,
    /// Holds the words asked for.
    Match,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ContextMemory {
    #[serde(flatten)]
    pub memory: Memory,
    pub reason: ContextReason,
}

/// What one dreaming pass did (D69): embeddings filled in, and near-duplicate current
/// memories retired (the older of a pair, or the unpinned one, stays).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DreamReport {
    pub project_key: String,
    /// Memories that had no embedding and got one (0 when no provider is configured).
    pub embedded: usize,
    /// Current memories retired as near-duplicates of another current memory.
    pub retired_duplicates: usize,
}

/// The memories to read before a task (D64): each once, in the order they should be read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct Context {
    pub project_key: String,
    /// The issue asked for, as `WEB-12`.
    pub issue_key: Option<String>,
    pub memories: Vec<ContextMemory>,
    /// The documents to read with them (D70): pinned, about the issue or its sprint, matching
    /// `q`, or else the newest accepted — each once. Absent in contexts written before D70.
    #[serde(default)]
    pub documents: Vec<crate::documents::ContextDocument>,
    /// The open action items to follow up (D71): overdue first, then by due date. Absent in
    /// contexts written before D71.
    #[serde(default)]
    pub action_items: Vec<crate::documents::DocumentItem>,
}
