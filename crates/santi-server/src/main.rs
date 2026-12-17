#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // SAN-209
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let json = std::env::var("SANTI_LOG_FORMAT").as_deref() != Ok("pretty");
    // SAN-227
    let sentry = santi_server::observability::sentry_options(|name| std::env::var(name).ok())
        .map_err(|error| format!("SANTI_SENTRY_DSN: {error}"))?;
    tracing::subscriber::set_global_default(santi_server::observability::subscriber(
        filter,
        json,
        std::io::stdout,
        sentry.as_ref(),
    ))?;
    let _sentry = sentry.map(sentry::init);
    let database_url = std::env::var("DATABASE_URL")?;
    let address = std::env::var("SANTI_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let web_dir = std::env::var("SANTI_WEB_DIR").unwrap_or_else(|_| "web/dist".into());
    // D39
    let cores = std::thread::available_parallelism().map_or(4, usize::from) as u32;
    let pool_size = match std::env::var("SANTI_DB_POOL") {
        Ok(size) => size.parse()?,
        Err(_) => (cores * 2).clamp(10, 50),
    };
    // SAN-213
    let (timeouts, warnings) = santi_server::timeouts::from_env(|name| std::env::var(name).ok());
    for warning in warnings {
        tracing::warn!("{warning}");
    }
    let pool = santi_server::timeouts::pool(database_url.parse()?, pool_size, &timeouts);
    santi_server::migrate(&pool).await?;
    // D44: Railway's edge is one proxy appending to X-Forwarded-For; locally there is none.
    let trusted_proxies = match std::env::var("SANTI_TRUSTED_PROXIES") {
        Ok(count) => count.parse()?,
        Err(_) => usize::from(std::env::var_os("RAILWAY_PROJECT_ID").is_some()),
    };
    let per_address = std::env::var("SANTI_IP_LIMITS").as_deref() != Ok("off");
    let limits = std::sync::Arc::new(santi_server::rate_limit::RateLimits::new(
        trusted_proxies,
        per_address,
    ));
    // D44
    let prune_limits = limits.clone();
    tokio::spawn(async move {
        let mut every_minute = tokio::time::interval(std::time::Duration::from_secs(60));
        loop {
            every_minute.tick().await;
            prune_limits.prune();
        }
    });
    // D45
    let legal_pages = std::env::var("SANTI_LEGAL_PAGES").as_deref() != Ok("off");
    // D68: open sign-up is off unless the operator turns it on (e.g. for the first account).
    let registration_open = matches!(
        std::env::var("SANTI_ALLOW_REGISTRATION").as_deref(),
        Ok("1") | Ok("true") | Ok("on")
    );
    let legal = santi_server::Legal::from_web_dir(
        legal_pages,
        registration_open,
        std::path::Path::new(&web_dir),
    );
    // D53
    let storage_config = santi_server::storage::StorageConfig::from_env()?;
    // SAN-205
    let backup_config =
        santi_server::backups::BackupConfig::from_vars(|name| std::env::var(name).ok())?;
    for warning in storage_config.startup_warnings(
        std::env::var_os("RAILWAY_ENVIRONMENT").is_some(),
        backup_config.is_some(),
    ) {
        tracing::warn!("{warning}");
    }
    let storage = santi_server::storage::Storage::new(&storage_config)?;
    if let Some(config) = backup_config {
        let (pool, storage) = (pool.clone(), storage.clone());
        tokio::spawn(async move {
            let mut every_5_minutes = tokio::time::interval(std::time::Duration::from_secs(300));
            let mut last_failure: Option<std::time::Instant> = None;
            loop {
                every_5_minutes.tick().await;
                if last_failure
                    .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(3600))
                {
                    continue;
                }
                let now = chrono::Utc::now();
                match santi_server::backups::run_if_due(&pool, &storage, &config, now).await {
                    Ok(Some(report)) => tracing::info!(
                        run = %report.run,
                        projects = report.projects,
                        duration_ms = report.duration.as_millis() as u64,
                        "backup done"
                    ),
                    Ok(None) => {}
                    Err(error) => {
                        last_failure = Some(std::time::Instant::now());
                        tracing::error!(?error, "backup failed; retrying in an hour");
                    }
                }
            }
        });
    }
    // D45 and OR-58: purge.
    let purge_pool = pool.clone();
    let purge_storage = storage.clone();
    tokio::spawn(async move {
        let mut hourly = tokio::time::interval(std::time::Duration::from_secs(60 * 60));
        loop {
            hourly.tick().await;
            match santi_server::purge_expired(&purge_pool).await {
                Ok((sessions, invites)) => tracing::info!(sessions, invites, "purge done"),
                Err(error) => tracing::error!(%error, "purge failed"),
            }
            match santi_server::purge_trash(&purge_pool, &purge_storage).await {
                Ok(projects) => tracing::info!(projects, "trash purge done"),
                Err(error) => tracing::error!(%error, "trash purge failed"),
            }
            match santi_server::purge_notifications(&purge_pool).await {
                Ok(notifications) => tracing::info!(notifications, "notification purge done"),
                Err(error) => tracing::error!(%error, "notification purge failed"),
            }
        }
    });
    // D69: embeddings and dreaming, both opt-in. The provider needs an API key; dreaming also
    // runs on demand (POST …/memories/dream) with or without one.
    let embedding = std::env::var("SANTI_EMBEDDING_API_KEY")
        .ok()
        .filter(|key| !key.trim().is_empty())
        .map(|api_key| {
            std::sync::Arc::new(santi_server::memory::embed::Provider::new(
                std::env::var("SANTI_EMBEDDING_URL")
                    .unwrap_or_else(|_| "https://api.openai.com/v1/embeddings".to_string()),
                api_key,
                std::env::var("SANTI_EMBEDDING_MODEL")
                    .unwrap_or_else(|_| "text-embedding-3-small".to_string()),
            ))
        });
    if let Ok(secs) = std::env::var("SANTI_DREAM_INTERVAL_SECS")
        && let Ok(secs) = secs.parse::<u64>()
        && secs > 0
    {
        let dream_pool = pool.clone();
        let dream_embedding = embedding.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(std::time::Duration::from_secs(secs));
            loop {
                tick.tick().await;
                let projects = {
                    use sqlx::Row as _;
                    sqlx::query("SELECT id, key FROM project ORDER BY id")
                        .map(|row: sqlx::postgres::PgRow| {
                            (row.get::<i64, _>(0), row.get::<String, _>(1))
                        })
                        .fetch_all(&dream_pool)
                        .await
                };
                match projects {
                    Ok(projects) => {
                        for (project_id, project_key) in projects {
                            match santi_server::memory::dream::dream(
                                &dream_pool,
                                dream_embedding.as_deref(),
                                project_id,
                                &project_key,
                            )
                            .await
                            {
                                Ok(report)
                                    if report.embedded > 0 || report.retired_duplicates > 0 =>
                                {
                                    tracing::info!(
                                        project = %project_key,
                                        embedded = report.embedded,
                                        retired = report.retired_duplicates,
                                        "dreaming done"
                                    );
                                }
                                Ok(_) => {}
                                Err(error) => {
                                    tracing::error!(project = %project_key, %error, "dreaming failed")
                                }
                            }
                        }
                    }
                    Err(error) => tracing::error!(%error, "dreaming: listing projects failed"),
                }
            }
        });
    }
    let listener = tokio::net::TcpListener::bind(address).await?;
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    axum::serve(
        listener,
        santi_server::app(
            santi_server::AppState {
                pool,
                limits,
                legal: std::sync::Arc::new(legal),
                storage,
                request_timeout: timeouts.request,
                public_url: santi_server::auth::domain::public_url(
                    std::env::var("SANTI_PUBLIC_URL").ok(),
                    std::env::var("RAILWAY_PUBLIC_DOMAIN").ok(),
                )
                .into(),
                embedding,
            },
            Some(std::path::Path::new(&web_dir)),
        )
        .into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    // SAN-227: returning drops the Sentry guard, which flushes pending events.
    .with_graceful_shutdown(async move {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = terminate.recv() => {}
        }
    })
    .await?;
    Ok(())
}
