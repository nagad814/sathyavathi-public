use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Register {
    pub email: String,
    pub password: String,
    pub display_name: String,
    /// Must be true when the instance requires its legal documents (D45): the person agrees to
    /// the Terms of Use and the Privacy Policy.
    #[serde(default)]
    pub accept_terms: bool,
    /// Must be true alongside `accept_terms`: the person declares being 18 or older.
    #[serde(default)]
    pub confirm_age: bool,
}

/// The instance's legal documents (D45). `required: false` when the operator turned them off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct LegalDocuments {
    pub required: bool,
    pub terms_version: String,
    pub privacy_version: String,
    /// D68: false when open sign-up is off; the web UI then hides every sign-up entry point.
    pub registration_open: bool,
}

/// Whether the caller accepted the current versions; the app asks again when they change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct LegalStatus {
    pub required: bool,
    pub terms_version: String,
    pub privacy_version: String,
    pub accepted: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AcceptLegal {
    #[serde(default)]
    pub accept_terms: bool,
    #[serde(default)]
    pub confirm_age: bool,
}

/// One row of the append-only acceptance record: `document` is `terms`, `privacy` or `age`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct LegalAcceptance {
    pub document: String,
    pub version: String,
    /// SHA-256 of the page the person was shown, when the server had it.
    pub text_hash: Option<String>,
    pub accepted_at: DateTime<Utc>,
}

/// A project the person joined through an invite link, and when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct InviteUse {
    pub project_key: String,
    pub joined_at: DateTime<Utc>,
}

#[derive(Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Login {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct User {
    pub id: i64,
    pub email: String,
    pub display_name: String,
    pub theme: Theme,
    /// Always `en`. Absent from older export files, and another tag in one written while other
    /// languages existed (D65); both read as English.
    #[serde(default, deserialize_with = "exported_language")]
    #[schema(required = true)]
    pub language: Language,
    /// IANA name, e.g. `Pacific/Auckland`; `null` means the browser's zone.
    pub time_zone: Option<String>,
    /// When the account first closed the welcome tour; `null` opens it once.
    pub tour_seen_at: Option<DateTime<Utc>>,
}

#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[cfg_attr(
    feature = "sqlx",
    derive(sqlx::Encode, sqlx::Decode),
    sqlx(rename_all = "snake_case")
)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Light,
    Dark,
    /// Follows the operating system.
    System,
}

/// BCP 47 tag of the web app's language. English alone (D65): the tag stays on the account and in
/// exports so that clients keep their shape, and `PATCH /api/me` refuses every other one.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[cfg_attr(feature = "sqlx", derive(sqlx::Encode, sqlx::Decode))]
pub enum Language {
    #[default]
    #[serde(rename = "en")]
    #[cfg_attr(feature = "sqlx", sqlx(rename = "en"))]
    En,
}

/// For an exported account: a file written while other languages existed may hold a tag this
/// version no longer has (D65), so the tag is read and the account is English either way.
/// Use with `#[serde(default, deserialize_with = "exported_language")]`.
pub fn exported_language<'de, D>(deserializer: D) -> Result<Language, D::Error>
where
    D: serde::Deserializer<'de>,
{
    String::deserialize(deserializer)?;
    Ok(Language::En)
}

/// Absent fields stay as they are; `"time_zone": null` goes back to the browser's zone.
#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateMe {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<Theme>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<Language>,
    /// IANA name, e.g. `Pacific/Auckland`.
    #[serde(
        default,
        deserialize_with = "crate::nullable_field",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<String>)]
    pub time_zone: Option<Option<String>>,
    /// Only `true`: stamps `tour_seen_at` the first time and keeps it afterwards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tour_seen: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateToken {
    pub name: String,
}

/// Returned once at creation; only the hash is stored (D23).
// No `Debug`: the token never reaches a log.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
pub struct CreatedToken {
    pub id: i64,
    pub name: String,
    pub token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ApiToken {
    pub id: i64,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

/// A signed-in browser (D60). `client` is a device label ("Chrome on macOS"), never the raw
/// user agent; `current` marks the caller's own session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Session {
    pub id: i64,
    pub client: String,
    pub created_at: DateTime<Utc>,
    pub last_used_at: DateTime<Utc>,
    pub current: bool,
}

/// No `Debug`: passwords never reach a log.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangePassword {
    pub current: String,
    pub new: String,
}

/// How many other sessions a password change or a bulk sign-out ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct SignedOut {
    pub signed_out: i64,
}

/// Deleting the account asks for the password again.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DeleteAccount {
    pub password: String,
}

/// The account a live reset link belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct PasswordResetPreview {
    pub email: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ResetPassword {
    pub password: String,
}

/// Everything santi holds about the caller (D45): the account, its API tokens (names only),
/// every project the caller administers, in full, and the home's stars and history.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AccountExport {
    pub exported_at: DateTime<Utc>,
    pub user: User,
    /// Every acceptance of the Terms of Use, the Privacy Policy and the age declaration.
    pub legal_acceptances: Vec<LegalAcceptance>,
    pub invite_uses: Vec<InviteUse>,
    pub api_tokens: Vec<ApiToken>,
    pub projects: Vec<ProjectExport>,
    /// Projects the caller is a plain member of: named here, owned by their admins.
    pub other_projects: Vec<crate::projects::Project>,
    pub home: crate::home::HomeExport,
    /// The caller's private memories in every project (D64); a restore does not take them back.
    #[serde(default)]
    pub private_memories: Vec<ExportedMemory>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProjectExport {
    pub project: crate::projects::Project,
    pub members: Vec<crate::projects::MemberInfo>,
    pub board: crate::boards::BoardSettings,
    pub sprints: Vec<crate::sprints::Sprint>,
    pub issues: Vec<crate::issues::Issue>,
    pub comments: Vec<ExportedComment>,
    /// Absent from older files.
    #[serde(default)]
    pub links: Vec<ExportedLink>,
    /// The memories shared with the project, retired ones included (D64). Absent from older files.
    #[serde(default)]
    pub memories: Vec<ExportedMemory>,
}

/// A memory shared with the project of an export (D64); `issue_key` names an issue of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ExportedMemory {
    /// The project's key at export time.
    pub project_key: String,
    pub kind: crate::memory::MemoryKind,
    pub text: String,
    pub issue_key: Option<String>,
    pub pinned: bool,
    pub retired_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// A link of an issue of the project (D59), read from that issue, the `source`; `target` may be
/// in another project and carries its key at export time.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ExportedLink {
    pub source: String,
    pub target: String,
    pub relation: crate::links::Relation,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ExportedComment {
    pub issue_key: String,
    pub author_id: i64,
    pub body: String,
    pub created_at: DateTime<Utc>,
    /// Last change of the text; null until a save changes it (D52).
    pub edited_at: Option<DateTime<Utc>>,
    pub edited_by_id: Option<i64>,
}

#[cfg(test)]
mod tests {
    use super::{Language, UpdateMe, User};

    #[test]
    fn a_user_from_an_export_older_than_languages_reads_as_english() {
        let old = serde_json::json!({
            "id": 1, "email": "ana@example.com", "display_name": "Ana", "theme": "dark",
            "time_zone": null, "tour_seen_at": null
        });

        let user: User = serde_json::from_value(old).unwrap();

        assert_eq!(user.language, Language::En);
    }

    #[test]
    fn a_user_from_an_export_written_in_another_language_reads_as_english() {
        for tag in ["es", "pt-BR", "pt-PT", "zh-CN"] {
            let old = serde_json::json!({
                "id": 1, "email": "ana@example.com", "display_name": "Ana", "theme": "dark",
                "language": tag, "time_zone": null, "tour_seen_at": null
            });

            let user: User = serde_json::from_value(old).unwrap();

            assert_eq!(user.language, Language::En, "{tag}");
            assert_eq!(serde_json::to_value(user).unwrap()["language"], "en");
        }
    }

    #[test]
    fn a_user_whose_language_is_not_a_tag_is_no_user() {
        let broken = serde_json::json!({
            "id": 1, "email": "ana@example.com", "display_name": "Ana", "theme": "dark",
            "language": null, "time_zone": null, "tour_seen_at": null
        });

        assert!(serde_json::from_value::<User>(broken).is_err());
    }

    #[test]
    fn the_api_speaks_english_alone() {
        assert_eq!(serde_json::to_value(Language::En).unwrap(), "en");

        let kept = serde_json::from_value::<UpdateMe>(serde_json::json!({ "language": "en" }));
        assert_eq!(kept.unwrap().language, Some(Language::En));

        for tag in ["es", "pt-BR", "pt-PT", "zh-CN", "pt-br", "en-US"] {
            let refused =
                serde_json::from_value::<UpdateMe>(serde_json::json!({ "language": tag }));
            assert!(refused.is_err(), "{tag}");
        }
    }
}
