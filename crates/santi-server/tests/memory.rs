mod common;

use axum::http::{Method, StatusCode};
use common::{PASSWORD, TestApp, body_json, json_request};
use serde_json::{Value, json};
use sqlx::PgPool;

async fn remember(app: &TestApp, body: Value) -> (StatusCode, Value) {
    app.post("/api/projects/SANTI/memories", body).await
}

async fn memory(app: &TestApp, text: &str) -> Value {
    let (status, body) = remember(app, json!({ "text": text })).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    body
}

async fn retire(app: &TestApp, id: i64) -> StatusCode {
    app.post(
        &format!("/api/projects/SANTI/memories/{id}/retire"),
        json!(null),
    )
    .await
    .0
}

async fn supersede(app: &TestApp, id: i64, text: &str) -> (StatusCode, Value) {
    app.post(
        &format!("/api/projects/SANTI/memories/{id}/supersede"),
        json!({ "text": text }),
    )
    .await
}

async fn listed(app: &TestApp, query: &str) -> Vec<Value> {
    let (status, page) = app
        .get(&format!("/api/projects/SANTI/memories{query}"))
        .await;
    assert_eq!(status, StatusCode::OK, "{page}");
    page["items"].as_array().unwrap().clone()
}

async fn texts(app: &TestApp, query: &str) -> Vec<String> {
    listed(app, query)
        .await
        .iter()
        .map(|memory| memory["text"].as_str().unwrap().to_string())
        .collect()
}

/// The texts a search for `query` returns, best first; a ranked page never has a next page.
async fn found(app: &TestApp, query: &str) -> Vec<String> {
    let (status, page) = app
        .get(&format!("/api/projects/SANTI/memories{query}"))
        .await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert!(page["next_cursor"].is_null(), "{page}");
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|memory| memory["text"].as_str().unwrap().to_string())
        .collect()
}

/// The context's memories as (text, why it is there), in reading order.
async fn context(app: &TestApp, query: &str) -> Vec<(String, String)> {
    let (status, context) = app
        .get(&format!("/api/projects/SANTI/context{query}"))
        .await;
    assert_eq!(status, StatusCode::OK, "{context}");
    context["memories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|memory| {
            (
                memory["text"].as_str().unwrap().to_string(),
                memory["reason"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn field_of(body: &Value) -> &str {
    body["errors"][0]["field"].as_str().unwrap_or_default()
}

/// The call is refused with `status`, and a validation problem names `field`.
async fn refused(
    app: &TestApp,
    method: Method,
    uri: &str,
    body: Option<Value>,
    status: StatusCode,
    field: &str,
) {
    let request = json_request(method, uri, app.token.as_deref(), body.clone());
    let response = app.send(request).await;
    let answered = response.status();
    let problem = body_json(response).await;
    assert_eq!(answered, status, "{uri} {body:?}: {problem}");
    assert_eq!(field_of(&problem), field, "{uri} {body:?}");
}

async fn memories_of(pool: &PgPool, user_id: i64) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT count(*) FROM memory WHERE author_id = $1")
        .bind(user_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn why(text: &str, reason: &str) -> (String, String) {
    (text.to_string(), reason.to_string())
}

const DECISION: &str = "We ship on Tuesdays, never on Fridays.";
const PAY_REPO: &str = "The payments service lives in the pay repo.";
const TASKS: &str = "I prefer tasks over stories";

#[sqlx::test]
async fn a_memory_is_kept_read_listed_filtered_and_paged(pool: PgPool) {
    let ana = TestApp::signed_in(pool.clone(), "ana@example.com").await;
    ana.create_project("SANTI", "scrum").await;
    ana.create_issue("SANTI", json!({ "summary": "Payments fail on Fridays" }))
        .await;

    let (created, decision) = remember(
        &ana,
        json!({
            "text": "  We ship on Tuesdays, never on Fridays.  ",
            "kind": "decision", "issue": "SANTI-1", "pinned": true
        }),
    )
    .await;
    assert_eq!(created, StatusCode::CREATED, "{decision}");
    assert_eq!(decision["kind"], "decision");
    assert_eq!(decision["scope"], "project");
    assert_eq!(decision["text"], DECISION);
    assert_eq!(decision["issue_key"], "SANTI-1");
    assert_eq!(decision["issue_summary"], "Payments fail on Fridays");
    assert_eq!(decision["pinned"], true);
    assert_eq!(decision["author_id"], ana.user_id);
    assert_eq!(decision["author_name"], "ana@example.com");
    assert!(decision["retired_at"].is_null());
    assert!(decision["created_at"].as_str().unwrap() <= decision["updated_at"].as_str().unwrap());

    let (status, shown) = ana
        .get(&format!("/api/projects/SANTI/memories/{}", decision["id"]))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(shown, decision);

    memory(&ana, PAY_REPO).await;
    let (status, preference) = remember(
        &ana,
        json!({ "text": TASKS, "scope": "private", "kind": "preference" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{preference}");
    assert_eq!(preference["scope"], "private");

    // Newest first; each filter narrows.
    assert_eq!(texts(&ana, "").await, [TASKS, PAY_REPO, DECISION]);
    assert_eq!(texts(&ana, "?kind=decision").await, [DECISION]);
    assert_eq!(texts(&ana, "?kind=preference&scope=private").await, [TASKS]);
    assert_eq!(texts(&ana, "?scope=project").await, [PAY_REPO, DECISION]);
    assert_eq!(texts(&ana, "?issue=1").await, [DECISION]);
    assert!(texts(&ana, "?issue=2").await.is_empty());
    assert!(texts(&ana, "?state=retired").await.is_empty());
    assert_eq!(listed(&ana, "?state=all").await.len(), 3);

    let (status, page) = ana.get("/api/projects/SANTI/memories?limit=2").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["items"].as_array().unwrap().len(), 2);
    let cursor = page["next_cursor"].as_i64().unwrap();
    let (status, next) = ana
        .get(&format!(
            "/api/projects/SANTI/memories?limit=2&cursor={cursor}"
        ))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(next["items"].as_array().unwrap().len(), 1);
    assert!(next["next_cursor"].is_null());

    for (query, status) in [
        ("?limit=0", StatusCode::UNPROCESSABLE_ENTITY),
        ("?limit=201", StatusCode::UNPROCESSABLE_ENTITY),
        ("?state=gone", StatusCode::BAD_REQUEST),
        ("?scope=team", StatusCode::BAD_REQUEST),
        ("?issue=one", StatusCode::BAD_REQUEST),
    ] {
        let uri = format!("/api/projects/SANTI/memories{query}");
        assert_eq!(ana.get(&uri).await.0, status, "{uri}");
    }
}

#[sqlx::test]
async fn the_same_text_again_answers_the_current_memory_unchanged(pool: PgPool) {
    let ana = TestApp::signed_in(pool, "ana@example.com").await;
    let bob = ana.another_user("bob@example.com").await;
    ana.create_project("SANTI", "kanban").await;
    ana.add_member("SANTI", &bob, "member").await;

    let first = memory(&ana, "Ship on Tuesdays").await;
    let (again, same) = remember(
        &ana,
        json!({ "text": "Ship on Tuesdays", "kind": "decision", "pinned": true }),
    )
    .await;
    let (status, mine) = remember(
        &ana,
        json!({ "text": "Ship on Tuesdays", "scope": "private" }),
    )
    .await;
    let (theirs, shared) = remember(&bob, json!({ "text": "Ship on Tuesdays" })).await;

    assert_eq!(again, StatusCode::OK);
    assert_eq!(same, first);
    assert_eq!(status, StatusCode::CREATED);
    assert_ne!(mine["id"], first["id"]);
    assert_eq!(theirs, StatusCode::OK);
    assert_eq!(shared, first);

    let id = first["id"].as_i64().unwrap();
    assert_eq!(retire(&ana, id).await, StatusCode::NO_CONTENT);
    let (returned, revived) = remember(&ana, json!({ "text": "Ship on Tuesdays" })).await;
    assert_eq!(returned, StatusCode::CREATED);
    assert_ne!(revived["id"], first["id"]);
}

#[sqlx::test]
async fn bad_writes_and_bad_reads_are_refused_by_field(pool: PgPool) {
    let ana = TestApp::signed_in(pool, "ana@example.com").await;
    ana.create_project("SANTI", "scrum").await;
    ana.create_project("OPS", "kanban").await;
    ana.create_issue("OPS", json!({ "summary": "Elsewhere" }))
        .await;
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;

    for (body, status, field) in [
        (json!({ "text": "   " }), unprocessable, "text"),
        (json!({ "text": "x".repeat(2001) }), unprocessable, "text"),
        (json!({ "text": "two\0lines" }), unprocessable, "text"),
        (json!({}), unprocessable, "text"),
        (
            json!({ "text": "Fine", "colour": "red" }),
            unprocessable,
            "colour",
        ),
        (
            json!({ "text": "Fine", "kind": "rumour" }),
            unprocessable,
            "kind",
        ),
        (
            json!({ "text": "Fine", "scope": "team" }),
            unprocessable,
            "scope",
        ),
        (
            json!({ "text": "Fine", "issue": "OPS-1" }),
            unprocessable,
            "issue",
        ),
        (
            json!({ "text": "Fine", "issue": "santi-1" }),
            unprocessable,
            "issue",
        ),
        (
            json!({ "text": "Fine", "issue": "12" }),
            unprocessable,
            "issue",
        ),
        (
            json!({ "text": "Fine", "issue": "SANTI-9" }),
            StatusCode::NOT_FOUND,
            "",
        ),
    ] {
        refused(
            &ana,
            Method::POST,
            "/api/projects/SANTI/memories",
            Some(body),
            status,
            field,
        )
        .await;
    }
    assert_eq!(
        ana.get("/api/projects/SANTI/memories/9").await.0,
        StatusCode::NOT_FOUND
    );

    let long = format!("/api/projects/SANTI/memories?q={}", "x".repeat(2001));
    for (uri, status, field) in [
        (
            "/api/projects/SANTI/memories?q=ship&limit=0".to_string(),
            unprocessable,
            "limit",
        ),
        (
            "/api/projects/SANTI/memories?q=ship&limit=51".to_string(),
            unprocessable,
            "limit",
        ),
        (long, unprocessable, "q"),
        (
            "/api/projects/SANTI/memories?q=a%00b".to_string(),
            unprocessable,
            "q",
        ),
        (
            "/api/projects/SANTI/context?limit=99".to_string(),
            unprocessable,
            "limit",
        ),
        (
            "/api/projects/SANTI/context?issue=9".to_string(),
            StatusCode::NOT_FOUND,
            "",
        ),
        (
            "/api/projects/SANTI/context?issue=one".to_string(),
            StatusCode::BAD_REQUEST,
            "",
        ),
    ] {
        refused(&ana, Method::GET, &uri, None, status, field).await;
    }

    assert!(found(&ana, "?q=ship").await.is_empty());
    let (status, context) = ana.get("/api/projects/SANTI/context").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(context["project_key"], "SANTI");
    assert!(context["issue_key"].is_null());
    assert_eq!(context["memories"], json!([]));
}

#[sqlx::test]
async fn private_memories_reach_their_author_alone_and_shared_ones_follow_the_comment_rule(
    pool: PgPool,
) {
    let ana = TestApp::signed_in(pool, "ana@example.com").await;
    let bob = ana.another_user("bob@example.com").await;
    ana.create_project("SANTI", "scrum").await;
    ana.add_member("SANTI", &bob, "member").await;
    let note = remember(
        &bob,
        json!({ "text": "Bob's own note", "scope": "private" }),
    )
    .await
    .1["id"]
        .as_i64()
        .unwrap();
    let shared = memory(&bob, "Bob's shared note").await["id"]
        .as_i64()
        .unwrap();
    let mine = memory(&ana, "Ana's shared note").await["id"]
        .as_i64()
        .unwrap();

    // The admin sees nothing of the private memory, not even that it exists.
    assert_eq!(
        texts(&ana, "?state=all").await,
        ["Ana's shared note", "Bob's shared note"]
    );
    assert_eq!(found(&ana, "?q=note").await.len(), 2);
    assert!(
        !context(&ana, "?q=own")
            .await
            .iter()
            .any(|(text, _)| text.starts_with("Bob's own"))
    );
    for (method, tail, body) in [
        (Method::GET, "", None),
        (Method::PATCH, "", Some(json!({ "text": "Hijacked" }))),
        (Method::DELETE, "", None),
        (Method::POST, "/retire", Some(json!(null))),
        (
            Method::POST,
            "/supersede",
            Some(json!({ "text": "Hijacked" })),
        ),
    ] {
        let uri = format!("/api/projects/SANTI/memories/{note}{tail}");
        let request = json_request(method, &uri, ana.token.as_deref(), body);
        assert_eq!(
            ana.send(request).await.status(),
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
    assert_eq!(texts(&bob, "?scope=private").await, ["Bob's own note"]);

    // A plain member changes neither another person's shared memory nor the admin's.
    for (method, tail, body) in [
        (Method::PATCH, "", Some(json!({ "text": "Hijacked" }))),
        (Method::DELETE, "", None),
        (Method::POST, "/retire", Some(json!(null))),
        (
            Method::POST,
            "/supersede",
            Some(json!({ "text": "Hijacked" })),
        ),
    ] {
        let uri = format!("/api/projects/SANTI/memories/{mine}{tail}");
        let request = json_request(method, &uri, bob.token.as_deref(), body);
        assert_eq!(
            bob.send(request).await.status(),
            StatusCode::FORBIDDEN,
            "{uri}"
        );
    }
    assert_eq!(
        texts(&ana, "?state=all").await,
        ["Ana's shared note", "Bob's shared note"]
    );

    // An admin may rewrite another member's shared memory; the author stays.
    let (status, edited) = ana
        .patch(
            &format!("/api/projects/SANTI/memories/{shared}"),
            json!({ "text": "Bob's shared note, clarified" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{edited}");
    assert_eq!(edited["author_name"], "bob@example.com");
    assert_eq!(
        found(&bob, "?q=clarified").await,
        ["Bob's shared note, clarified"]
    );
}

#[sqlx::test]
async fn search_needs_every_content_word_and_ranks_phrase_then_shorter_then_newer(pool: PgPool) {
    let ana = TestApp::signed_in(pool, "ana@example.com").await;
    ana.create_project("SANTI", "kanban").await;
    const FRIDAYS: &str = "Deploy on Fridays";
    const TUESDAYS: &str = "We never deploy on Fridays, only on Tuesdays";
    const SCRIPT: &str = "The deploy script fails on Fridays";
    const QUIET: &str = "Fridays are quiet";
    const SURE: &str = "100% sure the deploy works";
    for text in [FRIDAYS, TUESDAYS, SCRIPT, QUIET, SURE] {
        memory(&ana, text).await;
    }

    // "on" is left out of the words but the whole phrase still ranks first.
    assert_eq!(
        found(&ana, "?q=deploy%20on%20Fridays").await,
        [FRIDAYS, TUESDAYS, SCRIPT]
    );
    // A question drops its function words; without a phrase match the shorter text wins.
    assert_eq!(
        found(&ana, "?q=How%20do%20we%20deploy%20on%20Fridays%3F").await,
        [FRIDAYS, SCRIPT, TUESDAYS]
    );
    assert_eq!(found(&ana, "?q=never%20deploy").await, [TUESDAYS]);
    // A wildcard character in the text matches itself.
    assert_eq!(found(&ana, "?q=100%25").await, [SURE]);
    // Both are 17 characters, so the newer one comes first.
    assert_eq!(found(&ana, "?q=Fridays&limit=2").await, [QUIET, FRIDAYS]);
    // Nothing to rank by: the newest memories answer, as a listing would.
    assert_eq!(
        found(&ana, "?q=").await,
        [SURE, QUIET, SCRIPT, TUESDAYS, FRIDAYS]
    );

    let indexer = memory(&ana, "Deploy the indexer on Fridays too").await;
    assert!(
        found(&ana, "?q=deploy%20indexer")
            .await
            .iter()
            .any(|text| text.contains("indexer"))
    );
    // A wildcard in the text matches itself: "50%off" does not find "50 off".
    memory(&ana, "Discount 50%off").await;
    memory(&ana, "Take 50 off").await;
    assert_eq!(found(&ana, "?q=50%25off").await, ["Discount 50%off"]);
    retire(&ana, indexer["id"].as_i64().unwrap()).await;
    assert!(found(&ana, "?q=deploy%20indexer").await.is_empty());
    assert_eq!(
        found(&ana, "?q=deploy%20indexer&state=all").await,
        ["Deploy the indexer on Fridays too"]
    );
}

/// SANTI-1 relates to SANTI-2; SANTI-3 stands apart.
async fn linked_issues(ana: &TestApp) {
    ana.create_project("SANTI", "scrum").await;
    for summary in ["Deploy fails", "Retry needed", "Duplicate report"] {
        ana.create_issue("SANTI", json!({ "summary": summary }))
            .await;
    }
    let (status, body) = ana
        .post(
            "/api/projects/SANTI/issues/1/links",
            json!({ "relation": "relates", "issue": "SANTI-2" }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
}

const EPIC: &str = "Always link bugs to their epic";
const ROOT_CAUSE: &str = "SANTI-1: the root cause is the Friday deploy";
const RETRY: &str = "SANTI-2 needs a retry";
const DUPLICATE: &str = "SANTI-3 is a duplicate of an older report";
const WEBHOOKS: &str = "The pay repo owns the webhooks";
const OWN_NOTE: &str = "My own note about deploys";

#[sqlx::test]
async fn context_reads_pinned_then_the_issue_then_linked_issues_then_the_rest(pool: PgPool) {
    let ana = TestApp::signed_in(pool, "ana@example.com").await;
    let bob = ana.another_user("bob@example.com").await;
    linked_issues(&ana).await;
    ana.add_member("SANTI", &bob, "member").await;
    remember(&ana, json!({ "text": EPIC, "pinned": true })).await;
    remember(&ana, json!({ "text": ROOT_CAUSE, "issue": "SANTI-1" })).await;
    remember(&ana, json!({ "text": RETRY, "issue": "SANTI-2" })).await;
    remember(&ana, json!({ "text": DUPLICATE, "issue": "SANTI-3" })).await;
    remember(&ana, json!({ "text": WEBHOOKS })).await;
    remember(&ana, json!({ "text": OWN_NOTE, "scope": "private" })).await;
    let old = memory(&ana, "A decision that no longer holds").await;
    retire(&ana, old["id"].as_i64().unwrap()).await;

    let (status, read) = ana.get("/api/projects/SANTI/context?issue=1").await;
    assert_eq!(status, StatusCode::OK, "{read}");
    assert_eq!(read["project_key"], "SANTI");
    assert_eq!(read["issue_key"], "SANTI-1");
    assert_eq!(read["memories"][1]["issue_key"], "SANTI-1");
    assert_eq!(read["memories"][1]["scope"], "project");
    assert!(read["memories"][1]["retired_at"].is_null());
    assert_eq!(
        context(&ana, "?issue=1").await,
        [
            why(EPIC, "pinned"),
            why(ROOT_CAUSE, "issue"),
            why(RETRY, "linked"),
            why(OWN_NOTE, "recent"),
            why(WEBHOOKS, "recent"),
            why(DUPLICATE, "recent"),
        ]
    );
    assert_eq!(
        context(&ana, "?issue=1&limit=4").await,
        [
            why(EPIC, "pinned"),
            why(ROOT_CAUSE, "issue"),
            why(RETRY, "linked"),
            why(OWN_NOTE, "recent"),
        ]
    );
    assert_eq!(
        context(&ana, "?q=retry").await,
        [why(EPIC, "pinned"), why(RETRY, "match")]
    );
    assert_eq!(
        context(&ana, "").await,
        [
            why(EPIC, "pinned"),
            why(OWN_NOTE, "recent"),
            why(WEBHOOKS, "recent"),
            why(DUPLICATE, "recent"),
            why(RETRY, "recent"),
            why(ROOT_CAUSE, "recent"),
        ]
    );

    // A teammate gets the same context without the author's private memory.
    assert_eq!(
        context(&bob, "?issue=1").await,
        [
            why(EPIC, "pinned"),
            why(ROOT_CAUSE, "issue"),
            why(RETRY, "linked"),
            why(WEBHOOKS, "recent"),
            why(DUPLICATE, "recent"),
        ]
    );
}

#[sqlx::test]
async fn a_new_memory_supersedes_an_old_one_and_inherits_what_is_left_out(pool: PgPool) {
    let ana = TestApp::signed_in(pool, "ana@example.com").await;
    let bob = ana.another_user("bob@example.com").await;
    ana.create_project("SANTI", "scrum").await;
    ana.add_member("SANTI", &bob, "member").await;
    for summary in ["First", "Second"] {
        ana.create_issue("SANTI", json!({ "summary": summary }))
            .await;
    }
    const OLD: &str = "We deploy on Fridays";
    const NEW: &str = "We deploy on Tuesdays";
    let old = remember(
        &ana,
        json!({ "text": OLD, "kind": "decision", "issue": "SANTI-1", "pinned": true }),
    )
    .await
    .1["id"]
        .as_i64()
        .unwrap();
    memory(&ana, "Taken already").await;

    let (status, new) = supersede(&ana, old, NEW).await;
    assert_eq!(status, StatusCode::CREATED, "{new}");
    assert_eq!(new["kind"], "decision");
    assert_eq!(new["scope"], "project");
    assert_eq!(new["issue_key"], "SANTI-1");
    assert_eq!(new["pinned"], true);
    assert_eq!(new["author_id"], ana.user_id);
    assert!(new["retired_at"].is_null());
    let (status, retired) = ana
        .get(&format!("/api/projects/SANTI/memories/{old}"))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(retired["retired_at"].is_string());
    assert_eq!(retired["text"], OLD);
    assert_eq!(texts(&ana, "").await, [NEW, "Taken already"]);
    assert_eq!(texts(&ana, "?state=retired").await, [OLD]);
    assert_eq!(listed(&ana, "?state=all").await.len(), 3);
    assert_eq!(
        texts(&ana, "?issue=1").await,
        [NEW],
        "the retired memory left the issue"
    );
    assert_eq!(context(&bob, "?q=Tuesdays").await, [why(NEW, "pinned")]);

    let conflict = StatusCode::CONFLICT;
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    let path = format!("/api/projects/SANTI/memories/{old}/supersede");
    refused(
        &ana,
        Method::POST,
        &path,
        Some(json!({ "text": "We deploy on Wednesdays" })),
        conflict,
        "",
    )
    .await;
    assert_eq!(
        ana.post(&path, json!({ "text": "We deploy on Wednesdays" }))
            .await
            .1["type"],
        "urn:santi:error:memory-retired"
    );
    refused(
        &ana,
        Method::POST,
        &path,
        Some(json!({ "text": "  " })),
        unprocessable,
        "text",
    )
    .await;

    let new_id = new["id"].as_i64().unwrap();
    let path = format!("/api/projects/SANTI/memories/{new_id}/supersede");
    // The replacement says something else than what it replaces.
    refused(
        &ana,
        Method::POST,
        &path,
        Some(json!({ "text": NEW })),
        unprocessable,
        "text",
    )
    .await;
    refused(
        &ana,
        Method::POST,
        &path,
        Some(json!({ "text": "Taken already" })),
        conflict,
        "",
    )
    .await;
    assert_eq!(
        ana.post(&path, json!({ "text": "Taken already" })).await.1["type"],
        "urn:santi:error:memory-exists"
    );
    refused(
        &ana,
        Method::POST,
        &path,
        Some(json!({ "text": "Fine", "issue": "SANTI-9" })),
        StatusCode::NOT_FOUND,
        "",
    )
    .await;
    refused(
        &bob,
        Method::POST,
        &path,
        Some(json!({ "text": "Bob's replacement" })),
        StatusCode::FORBIDDEN,
        "",
    )
    .await;
    refused(
        &ana,
        Method::POST,
        "/api/projects/SANTI/memories/99/supersede",
        Some(json!({ "text": "Nothing to replace" })),
        StatusCode::NOT_FOUND,
        "",
    )
    .await;

    // What the request says wins over what the old memory had.
    let (status, explicit) = ana
        .post(
            &path,
            json!({ "text": "We deploy on Wednesdays", "kind": "fact", "scope": "private", "issue": null, "pinned": false }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{explicit}");
    assert_eq!(explicit["kind"], "fact");
    assert_eq!(explicit["scope"], "private");
    assert!(explicit["issue_key"].is_null());
    assert_eq!(explicit["pinned"], false);
    // The replacement of a private memory with no issue inherits all of that.
    let (status, moved) = supersede(
        &ana,
        explicit["id"].as_i64().unwrap(),
        "We deploy on Thursdays",
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{moved}");
    assert!(moved["issue_key"].is_null());
    assert_eq!(moved["scope"], "private");
    assert_eq!(moved["kind"], "fact");
    assert_eq!(moved["pinned"], false);
    assert_eq!(listed(&ana, "?state=retired").await.len(), 3);
}

#[sqlx::test]
async fn a_memory_is_edited_retired_and_forgotten(pool: PgPool) {
    let ana = TestApp::signed_in(pool, "ana@example.com").await;
    ana.create_project("SANTI", "kanban").await;
    for summary in ["First", "Second"] {
        ana.create_issue("SANTI", json!({ "summary": summary }))
            .await;
    }
    let mine = memory(&ana, "First draft").await;
    memory(&ana, "Taken already").await;
    let kept = memory(&ana, "Kept privately").await;
    let id = mine["id"].as_i64().unwrap();
    let path = format!("/api/projects/SANTI/memories/{id}");
    ana.patch(
        &format!("/api/projects/SANTI/memories/{}", kept["id"]),
        json!({ "scope": "private" }),
    )
    .await;

    let (status, edited) = ana
        .patch(
            &path,
            json!({ "text": "  Second draft  ", "kind": "decision", "scope": "private", "pinned": true }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{edited}");
    assert_eq!(edited["text"], "Second draft");
    assert_eq!(edited["kind"], "decision");
    assert_eq!(edited["scope"], "private");
    assert_eq!(edited["pinned"], true);
    assert!(edited["updated_at"].as_str() >= mine["updated_at"].as_str());

    let (status, about) = ana.patch(&path, json!({ "issue": "SANTI-2" })).await;
    assert_eq!(status, StatusCode::OK, "{about}");
    assert_eq!(about["issue_key"], "SANTI-2");
    assert_eq!(about["issue_summary"], "Second");
    // The same issue again changes nothing: the memory comes back as it was.
    let (status, same) = ana.patch(&path, json!({ "issue": "SANTI-2" })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(same, about);
    let (status, detached) = ana.patch(&path, json!({ "issue": null })).await;
    assert_eq!(status, StatusCode::OK, "{detached}");
    assert!(detached["issue_key"].is_null());
    assert_eq!(detached["text"], "Second draft");
    // Clearing an issue it no longer has changes nothing either.
    let (status, still) = ana.patch(&path, json!({ "issue": null })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(still, detached);

    // Another current memory of the same scope has that text (a shared one would not clash).
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    refused(
        &ana,
        Method::PATCH,
        &path,
        Some(json!({ "text": "Kept privately" })),
        StatusCode::CONFLICT,
        "",
    )
    .await;
    assert_eq!(
        ana.patch(&path, json!({ "text": "Kept privately" }))
            .await
            .1["type"],
        "urn:santi:error:memory-exists"
    );
    refused(
        &ana,
        Method::PATCH,
        &path,
        Some(json!({ "text": "  " })),
        unprocessable,
        "text",
    )
    .await;
    refused(
        &ana,
        Method::PATCH,
        &path,
        Some(json!({ "colour": "red" })),
        unprocessable,
        "colour",
    )
    .await;
    refused(
        &ana,
        Method::PATCH,
        &path,
        Some(json!({ "issue": "SANTI-9" })),
        StatusCode::NOT_FOUND,
        "",
    )
    .await;
    refused(
        &ana,
        Method::PATCH,
        "/api/projects/SANTI/memories/99",
        Some(json!({ "text": "Nowhere" })),
        StatusCode::NOT_FOUND,
        "",
    )
    .await;

    assert_eq!(retire(&ana, id).await, StatusCode::NO_CONTENT);
    let (status, retired) = ana.get(&path).await;
    assert_eq!(status, StatusCode::OK);
    assert!(retired["retired_at"].is_string());
    assert_eq!(texts(&ana, "").await, ["Kept privately", "Taken already"]);
    assert_eq!(retire(&ana, id).await, StatusCode::CONFLICT);
    // A retired memory can still be corrected; it stays retired.
    let (status, still) = ana.patch(&path, json!({ "text": "Third draft" })).await;
    assert_eq!(status, StatusCode::OK, "{still}");
    assert!(still["retired_at"].is_string());

    assert_eq!(ana.delete(&path).await.0, StatusCode::NO_CONTENT);
    assert_eq!(ana.get(&path).await.0, StatusCode::NOT_FOUND);
    assert_eq!(ana.delete(&path).await.0, StatusCode::NOT_FOUND);
    assert_eq!(
        texts(&ana, "?state=all").await,
        ["Kept privately", "Taken already"]
    );
}

#[sqlx::test]
async fn an_archived_project_keeps_its_memories_read_only(pool: PgPool) {
    let ana = TestApp::signed_in(pool, "ana@example.com").await;
    ana.create_project("SANTI", "scrum").await;
    let kept = memory(&ana, "Ship on Tuesdays").await;
    let id = kept["id"].as_i64().unwrap();
    assert_eq!(
        ana.post("/api/projects/SANTI/archive", json!(null)).await.0,
        StatusCode::NO_CONTENT
    );

    let (refused, problem) = remember(&ana, json!({ "text": "Too late" })).await;
    assert_eq!(refused, StatusCode::CONFLICT);
    assert_eq!(problem["type"], "urn:santi:error:project-archived");
    for (method, tail, body) in [
        (Method::PATCH, "", json!({ "text": "Edited" })),
        (Method::DELETE, "", json!(null)),
        (Method::POST, "/retire", json!(null)),
        (Method::POST, "/supersede", json!({ "text": "Replacement" })),
    ] {
        let uri = format!("/api/projects/SANTI/memories/{id}{tail}");
        let request = json_request(method, &uri, ana.token.as_deref(), Some(body));
        assert_eq!(
            ana.send(request).await.status(),
            StatusCode::CONFLICT,
            "{uri}"
        );
    }
    assert_eq!(texts(&ana, "").await, ["Ship on Tuesdays"]);
    assert_eq!(found(&ana, "?q=ship").await, ["Ship on Tuesdays"]);
    assert_eq!(context(&ana, "").await.len(), 1);

    assert_eq!(
        ana.post("/api/projects/SANTI/unarchive", json!(null))
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        ana.delete(&format!("/api/projects/SANTI/memories/{id}"))
            .await
            .0,
        StatusCode::NO_CONTENT
    );
}

#[sqlx::test]
async fn a_memory_outlives_its_issue_and_goes_with_its_project(pool: PgPool) {
    let ana = TestApp::signed_in(pool.clone(), "ana@example.com").await;
    ana.create_project("SANTI", "scrum").await;
    ana.create_issue("SANTI", json!({ "summary": "Gone soon" }))
        .await;
    let about = remember(
        &ana,
        json!({ "text": "SANTI-1 was caused by the cache", "issue": "SANTI-1" }),
    )
    .await
    .1;
    assert_eq!(about["issue_key"], "SANTI-1");

    assert_eq!(
        ana.delete("/api/projects/SANTI/issues/1").await.0,
        StatusCode::NO_CONTENT
    );

    let (status, kept) = ana
        .get(&format!("/api/projects/SANTI/memories/{}", about["id"]))
        .await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    assert!(kept["issue_key"].is_null());
    assert!(kept["issue_summary"].is_null());
    assert_eq!(kept["text"], "SANTI-1 was caused by the cache");

    assert_eq!(
        ana.post("/api/projects/SANTI/trash", json!(null)).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        ana.get("/api/projects/SANTI/memories").await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        ana.delete("/api/projects/SANTI").await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(memories_of(&pool, ana.user_id).await, 0);
}

#[sqlx::test]
async fn leaving_or_erasing_an_account_takes_private_memories_and_keeps_shared_ones(pool: PgPool) {
    let ana = TestApp::signed_in(pool.clone(), "ana@example.com").await;
    let bob = ana.another_user("bob@example.com").await;
    let carol = ana.another_user("carol@example.com").await;
    ana.create_project("SANTI", "scrum").await;
    ana.add_member("SANTI", &bob, "member").await;
    ana.add_member("SANTI", &carol, "member").await;
    for (app, name) in [(&bob, "Bob"), (&carol, "Carol")] {
        remember(app, json!({ "text": format!("{name}'s shared note") })).await;
        remember(
            app,
            json!({ "text": format!("{name}'s private note"), "scope": "private" }),
        )
        .await;
    }

    assert_eq!(
        ana.delete(&format!("/api/projects/SANTI/members/{}", bob.user_id))
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(memories_of(&pool, bob.user_id).await, 1);
    assert_eq!(memories_of(&pool, carol.user_id).await, 2);

    let request = json_request(
        Method::DELETE,
        "/api/me",
        carol.token.as_deref(),
        Some(json!({ "password": PASSWORD })),
    );
    assert_eq!(carol.send(request).await.status(), StatusCode::NO_CONTENT);
    assert_eq!(memories_of(&pool, carol.user_id).await, 1);
    let left = listed(&ana, "?state=all").await;
    assert_eq!(left.len(), 2);
    assert_eq!(
        (
            left[0]["text"].as_str().unwrap(),
            left[0]["author_name"].as_str().unwrap()
        ),
        ("Carol's shared note", "Deleted user")
    );
    assert_eq!(left[1]["text"], "Bob's shared note");
    assert_eq!(left[1]["author_name"], "bob@example.com");
}

#[sqlx::test]
async fn exports_carry_memories_and_a_restore_brings_the_shared_ones_back(pool: PgPool) {
    let ana = TestApp::signed_in(pool, "ana@example.com").await;
    let bob = ana.another_user("bob@example.com").await;
    linked_issues(&ana).await;
    ana.add_member("SANTI", &bob, "member").await;
    const DECISION: &str = "Ship on Tuesdays";
    const RETIRED: &str = "We shipped on Mondays";
    remember(
        &ana,
        json!({ "text": DECISION, "kind": "decision", "issue": "SANTI-1", "pinned": true }),
    )
    .await;
    let old = memory(&ana, RETIRED).await;
    retire(&ana, old["id"].as_i64().unwrap()).await;
    remember(
        &ana,
        json!({ "text": "Ana's own note", "scope": "private" }),
    )
    .await;
    remember(
        &bob,
        json!({ "text": "Bob's own note", "scope": "private" }),
    )
    .await;

    // A project's export carries its shared memories; the account's carries the private ones.
    let (status, export) = ana.get("/api/me/export").await;
    assert_eq!(status, StatusCode::OK, "{export}");
    let memories = export["projects"][0]["memories"].as_array().unwrap();
    assert_eq!(memories.len(), 2);
    assert_eq!(
        (
            memories[0]["project_key"].as_str().unwrap(),
            memories[0]["issue_key"].as_str().unwrap(),
            memories[0]["kind"].as_str().unwrap()
        ),
        ("SANTI", "SANTI-1", "decision")
    );
    assert_eq!(memories[0]["pinned"], true);
    assert!(memories[0]["retired_at"].is_null());
    assert!(memories[0]["created_at"].is_string() && memories[0]["updated_at"].is_string());
    assert_eq!(memories[1]["text"], RETIRED);
    assert!(memories[1]["retired_at"].is_string());
    assert_eq!(export["private_memories"][0]["text"], "Ana's own note");
    assert_eq!(export["private_memories"][0]["project_key"], "SANTI");
    let (_, bob_export) = bob.get("/api/me/export").await;
    assert_eq!(bob_export["private_memories"][0]["text"], "Bob's own note");

    // A file santi could not have written is refused, naming the memory and its field.
    let file_with = |change: fn(&mut Vec<Value>)| {
        let mut file = export["projects"][0].clone();
        change(file["memories"].as_array_mut().unwrap());
        file
    };
    let other_project = |memories: &mut Vec<Value>| memories[0]["project_key"] = json!("OPS");
    let missing_issue = |memories: &mut Vec<Value>| memories[0]["issue_key"] = json!("SANTI-9");
    let foreign_issue = |memories: &mut Vec<Value>| memories[0]["issue_key"] = json!("OPS-1");
    let blank_text = |memories: &mut Vec<Value>| memories[0]["text"] = json!("   ");
    let repeated = |memories: &mut Vec<Value>| memories.push(memories[0].clone());
    for (file, field) in [
        (file_with(other_project), "memories[0].project_key"),
        (file_with(missing_issue), "memories[0].issue_key"),
        (file_with(foreign_issue), "memories[0].issue_key"),
        (file_with(blank_text), "memories[0].text"),
        (file_with(repeated), "memories[2].text"),
    ] {
        refused(
            &ana,
            Method::POST,
            "/api/projects/restore",
            Some(file),
            StatusCode::UNPROCESSABLE_ENTITY,
            field,
        )
        .await;
    }

    let file = export["projects"][0].clone();
    let purge = || {
        let ana = ana.clone();
        async move {
            assert_eq!(
                ana.post("/api/projects/SANTI/trash", json!(null)).await.0,
                StatusCode::NO_CONTENT
            );
            assert_eq!(
                ana.delete("/api/projects/SANTI").await.0,
                StatusCode::NO_CONTENT
            );
        }
    };
    purge().await;
    let (status, restored) = ana.post("/api/projects/restore", file.clone()).await;
    assert_eq!(status, StatusCode::CREATED, "{restored}");
    let back = listed(&ana, "?state=all").await;
    assert_eq!(back.len(), 2, "{back:?}");
    assert_eq!(
        (
            back[0]["text"].as_str().unwrap(),
            back[0]["scope"].as_str().unwrap(),
            back[0]["retired_at"].is_string()
        ),
        (RETIRED, "project", true)
    );
    assert_eq!(back[1]["text"], DECISION);
    assert_eq!(back[1]["issue_key"], "SANTI-1");
    assert_eq!(back[1]["issue_summary"], "Deploy fails");
    assert_eq!(back[1]["pinned"], true);
    assert!(back.iter().all(|memory| memory["author_id"] == ana.user_id));

    // A file from before memories still restores.
    let mut older = file;
    older.as_object_mut().unwrap().remove("memories").unwrap();
    purge().await;
    let (status, _) = ana.post("/api/projects/restore", older).await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(listed(&ana, "?state=all").await.is_empty());
}

#[sqlx::test]
async fn memory_routes_need_a_signed_in_member(pool: PgPool) {
    let ana = TestApp::signed_in(pool.clone(), "ana@example.com").await;
    let stranger = ana.another_user("stranger@example.com").await;
    let anonymous = TestApp::anonymous(pool);
    ana.create_project("SANTI", "kanban").await;
    for (app, status) in [
        (&stranger, StatusCode::NOT_FOUND),
        (&anonymous, StatusCode::UNAUTHORIZED),
    ] {
        let base = "/api/projects/SANTI";
        let get = [
            format!("{base}/memories"),
            format!("{base}/memories?q=ship"),
            format!("{base}/context"),
            format!("{base}/memories/1"),
        ];
        for uri in get {
            assert_eq!(app.get(&uri).await.0, status, "{uri}");
        }
        let writes = [
            (
                Method::POST,
                format!("{base}/memories"),
                json!({ "text": "Nowhere" }),
            ),
            (
                Method::PATCH,
                format!("{base}/memories/1"),
                json!({ "text": "Nowhere" }),
            ),
            (Method::DELETE, format!("{base}/memories/1"), json!(null)),
            (
                Method::POST,
                format!("{base}/memories/1/retire"),
                json!(null),
            ),
            (
                Method::POST,
                format!("{base}/memories/1/supersede"),
                json!({ "text": "Nowhere" }),
            ),
        ];
        for (method, uri, body) in writes {
            let request = json_request(method, &uri, app.token.as_deref(), Some(body));
            assert_eq!(app.send(request).await.status(), status, "{uri}");
        }
    }
}

async fn set_embedding(pool: &PgPool, id: i64, embedding: &[f32]) {
    sqlx::query("UPDATE memory SET embedding = $1 WHERE id = $2")
        .bind(embedding)
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test]
async fn dreaming_retires_the_later_duplicate_and_admins_only(pool: PgPool) {
    let ana = TestApp::signed_in(pool.clone(), "ana@example.com").await;
    ana.create_project("SANTI", "scrum").await;
    let first = memory(&ana, "Tokens expire after ninety days.").await;
    let second = memory(&ana, "API tokens expire after 90 days.").await;
    set_embedding(&pool, first["id"].as_i64().unwrap(), &[1.0, 0.0]).await;
    set_embedding(&pool, second["id"].as_i64().unwrap(), &[1.0, 0.0]).await;

    let bob = ana.another_user("bob@example.com").await;
    ana.add_member("SANTI", &bob, "member").await;
    let (status, _) = bob
        .post("/api/projects/SANTI/memories/dream", json!(null))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, report) = ana
        .post("/api/projects/SANTI/memories/dream", json!(null))
        .await;
    assert_eq!(status, StatusCode::OK, "{report}");
    assert_eq!(report["project_key"], "SANTI");
    assert_eq!(report["embedded"], 0);
    assert_eq!(report["retired_duplicates"], 1);
    assert_eq!(
        texts(&ana, "").await,
        vec!["Tokens expire after ninety days.".to_string()]
    );
    assert_eq!(
        texts(&ana, "?state=retired").await,
        vec!["API tokens expire after 90 days.".to_string()]
    );
}

/// A stub OpenAI-compatible embeddings endpoint: texts holding "auth" embed to [1, 0],
/// everything else to [0, 1]. Returns the base URL to configure a provider with.
async fn stub_embeddings() -> String {
    use axum::Json;
    use axum::routing::post;
    let app = axum::Router::new().route(
        "/embeddings",
        post(|Json(input): Json<Value>| async move {
            let text = input["input"].as_str().unwrap_or_default().to_lowercase();
            let embedding = if text.contains("auth") {
                vec![1.0, 0.0]
            } else {
                vec![0.0, 1.0]
            };
            Json(json!({ "data": [{ "embedding": embedding }] }))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("http://{addr}/embeddings")
}

#[sqlx::test]
async fn search_finds_meaning_through_the_embedding_provider(pool: PgPool) {
    let provider = std::sync::Arc::new(santi_server::memory::embed::Provider::new(
        stub_embeddings().await,
        "test-key".to_string(),
        "stub-model".to_string(),
    ));
    let app = TestApp {
        router: santi_server::app(
            santi_server::AppState {
                embedding: Some(provider),
                ..santi_server::AppState::new(pool)
            },
            None,
        ),
        token: None,
        user_id: 0,
    };
    let ana = app.another_user("ana@example.com").await;
    ana.create_project("SANTI", "scrum").await;
    memory(&ana, "Auth tokens expire after ninety days.").await;
    memory(&ana, "Billing invoices are issued monthly.").await;

    // No word of "authentication" appears in either memory; meaning still finds the first.
    assert_eq!(
        found(&ana, "?q=authentication").await,
        vec!["Auth tokens expire after ninety days.".to_string()]
    );
}
