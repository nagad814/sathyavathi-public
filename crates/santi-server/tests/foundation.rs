mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::TestApp;
use sqlx::PgPool;

#[sqlx::test]
async fn unknown_route_returns_not_found_problem(pool: PgPool) {
    let app = TestApp::anonymous(pool);

    let response = app
        .send(Request::get("/nope").body(Body::empty()).unwrap())
        .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/problem+json"
    );
    let body = common::body_json(response).await;
    assert_eq!(body["type"], "urn:santi:error:not-found");
    assert_eq!(body["status"], 404);
}

#[sqlx::test]
async fn openapi_document_lists_health_and_problem(pool: PgPool) {
    let app = TestApp::anonymous(pool);

    let (status, body) = app.get("/openapi.json").await;

    assert_eq!(status, StatusCode::OK);
    assert!(body["paths"]["/health"]["get"].is_object());
    assert!(body["components"]["schemas"]["Problem"].is_object());
}

#[sqlx::test]
async fn docs_page_is_served(pool: PgPool) {
    let app = TestApp::anonymous(pool);

    let response = app
        .send(Request::get("/docs/").body(Body::empty()).unwrap())
        .await;

    assert_eq!(response.status(), StatusCode::OK);
    let content_type = response.headers()[header::CONTENT_TYPE].to_str().unwrap();
    assert!(content_type.starts_with("text/html"));
}

#[sqlx::test]
async fn responses_are_gzip_compressed_when_accepted(pool: PgPool) {
    let app = TestApp::anonymous(pool);
    let request = Request::get("/openapi.json")
        .header(header::ACCEPT_ENCODING, "gzip")
        .body(Body::empty())
        .unwrap();

    let response = app.send(request).await;

    assert_eq!(response.headers()[header::CONTENT_ENCODING], "gzip");
}

#[sqlx::test]
async fn responses_are_brotli_compressed_when_accepted(pool: PgPool) {
    let app = TestApp::anonymous(pool);
    let request = Request::get("/openapi.json")
        .header(header::ACCEPT_ENCODING, "br")
        .body(Body::empty())
        .unwrap();

    let response = app.send(request).await;

    assert_eq!(response.headers()[header::CONTENT_ENCODING], "br");
}

#[sqlx::test(migrations = false)]
async fn migrations_apply_to_an_empty_database(pool: PgPool) {
    santi_server::migrate(&pool).await.unwrap();

    let installed: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        installed,
        [1, 2, 3],
        "one baseline (D66), then the embeddings migration (D69), then documents (D70/D71)"
    );
    let extension: i64 =
        sqlx::query_scalar("SELECT count(*) FROM pg_extension WHERE extname = 'pg_trgm'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(extension, 1);
}

/// D66: `scripts/mark-baseline.sql` is the one manual step a database that ran santi's migrations
/// needs. It refuses a database without all thirty-five and writes the baseline's own checksum.
#[sqlx::test(migrations = false)]
async fn marking_a_database_as_baselined_writes_the_baseline_checksum(pool: PgPool) {
    use sha2::{Digest, Sha384};

    const SCRIPT: &str = include_str!("../../../scripts/mark-baseline.sql");
    const BASELINE: &str = include_str!("../migrations/0001_baseline.sql");
    let checksum: String = Sha384::digest(BASELINE.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    santi_server::migrate(&pool).await.unwrap();
    // Drop post-baseline migrations: a database as 0.35.1 left it had none of them.
    sqlx::query("DELETE FROM _sqlx_migrations WHERE version > 1")
        .execute(&pool)
        .await
        .unwrap();
    // Thirty-five applied, the last one recorded.
    sqlx::query(
        "UPDATE _sqlx_migrations
         SET version = 35, description = 'english only', checksum = '\\x00'::bytea",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::raw_sql(SCRIPT).execute(&pool).await.unwrap();

    let marked: (i64, String, bool, String) = sqlx::query_as(
        "SELECT version, description, success, encode(checksum, 'hex') FROM _sqlx_migrations",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(marked, (1, "baseline".into(), true, checksum));

    // Not a database that held all thirty-five: nothing is marked.
    sqlx::query("DELETE FROM _sqlx_migrations")
        .execute(&pool)
        .await
        .unwrap();

    assert!(sqlx::raw_sql(SCRIPT).execute(&pool).await.is_err());

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}
