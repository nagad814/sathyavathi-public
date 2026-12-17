mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, body_json, json_request};
use serde_json::{Value, json};
use sqlx::PgPool;

async fn create(app: &TestApp, body: Value) -> (StatusCode, Value) {
    app.post("/api/projects/SANTI/documents", body).await
}

async fn created(app: &TestApp, body: Value) -> Value {
    let (status, document) = create(app, body).await;
    assert_eq!(status, StatusCode::CREATED, "{document}");
    document
}

async fn shown(app: &TestApp, id: i64) -> Value {
    let (status, document) = app
        .get(&format!("/api/projects/SANTI/documents/{id}"))
        .await;
    assert_eq!(status, StatusCode::OK, "{document}");
    document
}

async fn patch(app: &TestApp, id: i64, body: Value) -> (StatusCode, Value) {
    let request = json_request(
        Method::PATCH,
        &format!("/api/projects/SANTI/documents/{id}"),
        app.token.as_deref(),
        Some(body),
    );
    let response = app.send(request).await;
    let status = response.status();
    (status, body_json(response).await)
}

async fn listed(app: &TestApp, query: &str) -> Vec<Value> {
    let (status, page) = app
        .get(&format!("/api/projects/SANTI/documents{query}"))
        .await;
    assert_eq!(status, StatusCode::OK, "{page}");
    page["items"].as_array().unwrap().clone()
}

fn titles(items: &[Value]) -> Vec<&str> {
    items
        .iter()
        .map(|doc| doc["title"].as_str().unwrap())
        .collect()
}

#[sqlx::test]
async fn a_document_is_kept_read_listed_and_filtered(pool: PgPool) {
    let ana = TestApp::signed_in(pool.clone(), "ana@example.com").await;
    ana.create_project("SANTI", "scrum").await;
    ana.create_issue("SANTI", json!({ "summary": "Payments fail on Fridays" }))
        .await;
    let sprint = ana.create_sprint("SANTI").await;

    let plan = created(
        &ana,
        json!({
            "title": " Q3 payments plan ", "kind": "plan", "status": "draft",
            "body": "# Goal\n\nStop losing Fridays.\n\n- [ ] Chase the invoice · due 2026-12-20\n",
            "labels": ["payments"], "issue": "SANTI-1", "sprint_id": sprint["id"],
            "pinned": true, "date": "2026-12-15", "icon": "📋"
        }),
    )
    .await;
    assert_eq!(plan["title"], "Q3 payments plan");
    assert_eq!(plan["kind"], "plan");
    assert_eq!(plan["status"], "draft");
    assert_eq!(plan["issue_key"], "SANTI-1");
    assert_eq!(plan["issue_summary"], "Payments fail on Fridays");
    assert_eq!(plan["sprint_id"], sprint["id"]);
    assert_eq!(plan["date"], "2026-12-15");
    assert_eq!(plan["pinned"], true);
    assert_eq!(plan["author_name"], "ana@example.com");
    assert_eq!(
        plan["excerpt"],
        "Goal Stop losing Fridays. Chase the invoice · due 2026-12-20"
    );
    assert_eq!(plan["items"][0]["title"], "Chase the invoice");
    assert_eq!(plan["items"][0]["due_date"], "2026-12-20");
    assert_eq!(plan["items"][0]["document_title"], "Q3 payments plan");

    let id = plan["id"].as_i64().unwrap();
    assert_eq!(shown(&ana, id).await, plan);

    created(
        &ana,
        json!({ "title": "ADR: ship Tuesdays", "kind": "adr", "status": "proposed" }),
    )
    .await;
    let adr = shown(
        &ana,
        listed(&ana, "?kind=adr").await[0]["id"].as_i64().unwrap(),
    )
    .await;
    assert!(
        adr["body"].as_str().unwrap().contains("## Decision"),
        "{adr}"
    );
    assert!(adr["body"].as_str().unwrap().contains("## Consequences"));

    let meeting = created(
        &ana,
        json!({ "title": "Standup notes", "kind": "meeting", "date": "2026-12-16" }),
    )
    .await;
    assert!(
        meeting["body"]
            .as_str()
            .unwrap()
            .contains("## Action items"),
        "{meeting}"
    );

    assert_eq!(
        titles(&listed(&ana, "").await),
        ["Standup notes", "ADR: ship Tuesdays", "Q3 payments plan"]
    );
    assert_eq!(
        titles(&listed(&ana, "?kind=plan").await),
        ["Q3 payments plan"]
    );
    assert_eq!(
        titles(&listed(&ana, "?status=proposed").await),
        ["ADR: ship Tuesdays"]
    );
    assert_eq!(
        titles(&listed(&ana, "?label=payments").await),
        ["Q3 payments plan"]
    );
    assert_eq!(
        titles(&listed(&ana, "?issue=1").await),
        ["Q3 payments plan"]
    );
    assert_eq!(
        titles(&listed(&ana, &format!("?sprint_id={}", sprint["id"])).await),
        ["Q3 payments plan"]
    );
    assert_eq!(
        titles(&listed(&ana, "?pinned=true").await),
        ["Q3 payments plan"]
    );
    assert_eq!(
        titles(&listed(&ana, "?q=payments").await),
        ["Q3 payments plan"]
    );
    assert_eq!(
        titles(&listed(&ana, "?q=losing").await),
        ["Q3 payments plan"]
    );
    assert!(listed(&ana, "?q=nothing").await.is_empty());

    // A change that changes nothing saves no version; a real one does, and keeps the old.
    let (status, same) = patch(&ana, id, json!({ "title": "Q3 payments plan" })).await;
    assert_eq!(status, StatusCode::OK, "{same}");
    assert_eq!(same["version"], 1);
    let (status, changed) = patch(&ana, id, json!({ "body": "# Goal\n\nChanged.\n" })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    assert_eq!(changed["version"], 2);
    assert_eq!(changed["updated_by_name"], "ana@example.com");
    assert!(changed["items"].as_array().unwrap().is_empty(), "{changed}");

    let (status, revisions) = ana
        .get(&format!("/api/projects/SANTI/documents/{id}/revisions"))
        .await;
    assert_eq!(status, StatusCode::OK, "{revisions}");
    assert_eq!(revisions.as_array().unwrap().len(), 1);
    let revision_id = revisions[0]["id"].as_i64().unwrap();
    assert_eq!(revisions[0]["title"], "Q3 payments plan");
    let (status, kept) = ana
        .get(&format!(
            "/api/projects/SANTI/documents/{id}/revisions/{revision_id}"
        ))
        .await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    assert!(
        kept["body"]
            .as_str()
            .unwrap()
            .contains("Stop losing Fridays")
    );

    let (status, restored) = ana
        .post(
            &format!("/api/projects/SANTI/documents/{id}/revisions/{revision_id}/restore"),
            json!(null),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{restored}");
    assert_eq!(restored["version"], 3);
    assert_eq!(restored["items"][0]["title"], "Chase the invoice");
    let (status, revisions) = ana
        .get(&format!("/api/projects/SANTI/documents/{id}/revisions"))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(revisions.as_array().unwrap().len(), 2);
}

#[sqlx::test]
async fn documents_nest_and_an_adr_supersedes_an_older_one(pool: PgPool) {
    let ana = TestApp::signed_in(pool.clone(), "ana@example.com").await;
    ana.create_project("SANTI", "scrum").await;

    let parent = created(&ana, json!({ "title": "Handbook" })).await;
    let child = created(
        &ana,
        json!({ "title": "Deploying", "parent_id": parent["id"] }),
    )
    .await;
    assert_eq!(child["parent_id"], parent["id"]);
    assert_eq!(child["parent_title"], "Handbook");
    let shown_parent = shown(&ana, parent["id"].as_i64().unwrap()).await;
    assert_eq!(shown_parent["children"][0]["title"], "Deploying");
    assert_eq!(
        titles(&listed(&ana, &format!("?parent_id={}", parent["id"])).await),
        ["Deploying"]
    );
    assert_eq!(titles(&listed(&ana, "?top_level=true").await), ["Handbook"]);

    // Nesting a document under its own child is a loop.
    let (status, refused) = patch(
        &ana,
        parent["id"].as_i64().unwrap(),
        json!({ "parent_id": child["id"] }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(refused["type"], "urn:santi:error:document-cycle");

    let first = created(
        &ana,
        json!({ "title": "ADR 1: Fridays", "kind": "adr", "status": "accepted" }),
    )
    .await;
    let second = created(
        &ana,
        json!({
            "title": "ADR 2: Tuesdays", "kind": "adr", "status": "accepted",
            "supersedes_id": first["id"]
        }),
    )
    .await;
    assert_eq!(second["supersedes_title"], "ADR 1: Fridays");
    let old = shown(&ana, first["id"].as_i64().unwrap()).await;
    assert_eq!(old["status"], "superseded");
    assert_eq!(old["superseded_by_id"], second["id"]);
    assert_eq!(old["superseded_by_title"], "ADR 2: Tuesdays");

    // Strangers and bad links get the usual answers.
    let bob = ana.another_user("bob@example.com").await;
    let (status, _) = bob
        .get(&format!("/api/projects/SANTI/documents/{}", parent["id"]))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, refused) = create(&ana, json!({ "title": "X", "parent_id": 99999 })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "parent_id");
    let (status, refused) = create(&ana, json!({ "title": "  " })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "title");
    let (status, refused) = create(&ana, json!({ "title": "X", "body": "é".repeat(65_537) })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "body");
}

#[sqlx::test]
async fn only_the_author_or_an_admin_changes_a_document(pool: PgPool) {
    let ana = TestApp::signed_in(pool.clone(), "ana@example.com").await;
    ana.create_project("SANTI", "scrum").await;
    let bob = ana.another_user("bob@example.com").await;
    ana.add_member("SANTI", &bob, "member").await;

    let doc = created(&ana, json!({ "title": "Ana's plan" })).await;
    let id = doc["id"].as_i64().unwrap();

    // Bob may read and write his own, but not Ana's.
    let (status, _) = bob
        .get(&format!("/api/projects/SANTI/documents/{id}"))
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, refused) = patch(&bob, id, json!({ "title": "Bob was here" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, _) = bob
        .delete(&format!("/api/projects/SANTI/documents/{id}"))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let own = created(&bob, json!({ "title": "Bob's notes" })).await;
    let own_id = own["id"].as_i64().unwrap();
    let (status, changed) = patch(&bob, own_id, json!({ "pinned": true })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");

    // An admin of the project may change anyone's.
    let carol = ana.another_user("carol@example.com").await;
    ana.add_member("SANTI", &carol, "admin").await;
    let (status, changed) = patch(&carol, id, json!({ "status": "archived" })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    assert_eq!(changed["status"], "archived");
    let (status, _) = carol
        .delete(&format!("/api/projects/SANTI/documents/{own_id}"))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = ana
        .get(&format!("/api/projects/SANTI/documents/{own_id}"))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn an_action_item_becomes_a_ticket_and_the_ticket_follows_the_document(pool: PgPool) {
    let ana = TestApp::signed_in(pool.clone(), "ana@example.com").await;
    ana.create_project("SANTI", "scrum").await;
    ana.create_issue("SANTI", json!({ "summary": "Existing work" }))
        .await;

    let doc = created(
        &ana,
        json!({
            "title": "Monday meeting",
            "kind": "meeting",
            "date": "2026-12-14",
            "body": "## Action items\n\n- [ ] Chase the invoice · due 2026-12-20\n- [x] Send the summary (SANTI-1)\n- [ ] Book the room due 2020-01-03\n"
        }),
    )
    .await;
    let id = doc["id"].as_i64().unwrap();
    assert_eq!(doc["items"].as_array().unwrap().len(), 3);
    // The hand-written key linked the second line to the existing ticket.
    assert_eq!(doc["items"][1]["issue_key"], "SANTI-1");
    assert_eq!(doc["items"][1]["issue_status_name"], "To Do");
    assert_eq!(doc["items"][1]["done"], true);

    let (status, items) = ana
        .get("/api/projects/SANTI/documents/items?overdue=true")
        .await;
    assert_eq!(status, StatusCode::OK, "{items}");
    assert_eq!(items.as_array().unwrap().len(), 1);
    assert_eq!(items[0]["title"], "Book the room");

    let item_id = doc["items"][0]["id"].as_i64().unwrap();
    let (status, converted) = ana
        .post(
            &format!("/api/projects/SANTI/documents/{id}/items/{item_id}/convert"),
            json!({ "priority": "high" }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{converted}");
    assert_eq!(converted["issue_key"], "SANTI-2");
    assert_eq!(converted["issue_summary"], "Chase the invoice");
    assert_eq!(converted["due_date"], "2026-12-20");

    // The key is written back onto the line, and a second conversion is refused.
    let after = shown(&ana, id).await;
    assert!(
        after["body"].as_str().unwrap().contains("(SANTI-2)"),
        "{after}"
    );
    assert_eq!(after["items"][0]["issue_key"], "SANTI-2");
    let (status, refused) = ana
        .post(
            &format!("/api/projects/SANTI/documents/{id}/items/{item_id}/convert"),
            json!({}),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(refused["type"], "urn:santi:error:item-converted");

    // The ticket is real: moving it to a done status shows back in the document.
    let (status, issue) = ana.get("/api/projects/SANTI/issues/2").await;
    assert_eq!(status, StatusCode::OK, "{issue}");
    let done_status = ana.status_id("SANTI", "Done").await;
    let request = json_request(
        Method::POST,
        "/api/projects/SANTI/issues/2/move",
        ana.token.as_deref(),
        Some(json!({ "status_id": done_status })),
    );
    let moved = ana.send(request).await;
    assert_eq!(moved.status(), StatusCode::OK, "{}", body_json(moved).await);
    let after = shown(&ana, id).await;
    assert_eq!(after["items"][0]["issue_done"], true);
    assert_eq!(after["items"][0]["issue_status_name"], "Done");

    // Checking the line off in the body is the other direction of the same sync.
    let (status, checked) = patch(
        &ana,
        id,
        json!({
            "body": after["body"].as_str().unwrap()
                .replace("- [ ] Chase the invoice", "- [x] Chase the invoice")
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{checked}");
    assert_eq!(checked["items"][0]["done"], true);
    assert_eq!(checked["items"][0]["issue_key"], "SANTI-2");

    // Open items across the project now hold only the overdue room booking.
    let (status, items) = ana
        .get("/api/projects/SANTI/documents/items?open=true")
        .await;
    assert_eq!(status, StatusCode::OK, "{items}");
    let titles: Vec<&str> = items
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["Book the room"]);
}

#[sqlx::test]
async fn the_context_carries_documents_and_open_action_items(pool: PgPool) {
    let ana = TestApp::signed_in(pool.clone(), "ana@example.com").await;
    ana.create_project("SANTI", "scrum").await;
    ana.create_issue("SANTI", json!({ "summary": "Payments fail on Fridays" }))
        .await;

    created(
        &ana,
        json!({
            "title": "Payments plan", "kind": "plan", "status": "accepted",
            "issue": "SANTI-1", "pinned": true,
            "body": "- [ ] Chase the invoice due 2026-12-20\n- [ ] Old follow-up due 2020-01-01\n"
        }),
    )
    .await;

    let (status, context) = ana.get("/api/projects/SANTI/context?issue=1").await;
    assert_eq!(status, StatusCode::OK, "{context}");
    assert_eq!(context["documents"].as_array().unwrap().len(), 1);
    assert_eq!(context["documents"][0]["title"], "Payments plan");
    assert_eq!(context["documents"][0]["reason"], "pinned");
    let items = context["action_items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["title"], "Old follow-up");
    assert_eq!(items[1]["title"], "Chase the invoice");
}
