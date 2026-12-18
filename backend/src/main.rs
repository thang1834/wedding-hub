//! Wedding Hub backend entrypoint.
//!
//! Fail-fast config, PostgreSQL store when `DATABASE_URL` is set (in-memory
//! development store otherwise), Redis cache with in-memory fallback, JSON
//! structured logs, graceful shutdown on Ctrl-C.

use std::sync::Arc;
use wedding_hub_backend::config::AppConfig;
use wedding_hub_backend::models::{Branch, Membership, Organization, User};
use wedding_hub_backend::store::{MemoryStore, SharedStore};
use wedding_hub_backend::{
    auth, booking, build_app, cache, growth, notifications, pg, platform_ext, AppState,
};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let config = match AppConfig::from_env() {
        Ok(config) => Arc::new(config),
        Err(message) => {
            tracing::error!(%message, "invalid configuration, aborting startup");
            std::process::exit(1);
        }
    };

    let store: SharedStore = if config.database_url.is_some() {
        match pg::connect_and_migrate(&config).await {
            Ok(store) => store,
            Err(message) => {
                tracing::error!(%message, "failed to connect to PostgreSQL / run migrations");
                std::process::exit(1);
            }
        }
    } else {
        tracing::warn!(
            "DATABASE_URL is not set: using in-memory dev store, all data is lost on restart"
        );
        Arc::new(MemoryStore::new())
    };

    let cache = cache::from_config(&config).await;
    let state = AppState {
        config: Arc::clone(&config),
        store,
        cache,
    };

    if config.seed_demo_data {
        seed_demo(&state).await;
    }

    notifications::spawn_worker(state.clone());
    growth::spawn_webhook_worker(state.clone());
    wedding_hub_backend::planning::spawn_reminder_worker(state.clone());
    platform_ext::spawn_push_worker(state.clone());
    platform_ext::spawn_integration_worker(state.clone());
    booking::spawn_hold_reminder_worker(state.clone());

    let address = format!("{}:{}", config.host, config.port);
    let listener = match tokio::net::TcpListener::bind(&address).await {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(%error, %address, "failed to bind listen address");
            std::process::exit(1);
        }
    };
    tracing::info!(
        %address,
        app_env = %config.app_env,
        store = state.store.kind(),
        cache = state.cache.kind(),
        "wedding-hub backend listening"
    );

    let app = build_app(state);
    if let Err(error) = axum::serve(listener, app)
        .with_graceful_shutdown(async {
            if let Err(error) = tokio::signal::ctrl_c().await {
                tracing::error!(%error, "failed to listen for ctrl-c");
            }
            tracing::info!("shutdown signal received, draining connections");
        })
        .await
    {
        tracing::error!(%error, "server error");
        std::process::exit(1);
    }
}

/// Demo account/organization for local development only. Skipped (with a
/// warning) when a real database is configured so demo credentials can never
/// land in a persistent environment by accident.
async fn seed_demo(state: &AppState) {
    if state.store.kind() != "memory" {
        tracing::warn!("SEED_DEMO_DATA is set but store is not in-memory; skipping demo seed");
        return;
    }
    let email = "demo@weddinghub.local";
    match state.store.user_by_email(email).await {
        Ok(Some(_)) => {
            tracing::info!("demo user already exists, skipping demo seed");
            return;
        }
        Ok(None) => {}
        Err(error) => {
            tracing::warn!(%error, "demo seed lookup failed");
            return;
        }
    }
    let password_hash = match auth::hash_password("Demo1234") {
        Ok(hash) => hash,
        Err(error) => {
            tracing::warn!(%error, "demo seed password hashing failed");
            return;
        }
    };
    let now = chrono::Utc::now();
    let user = User {
        id: uuid::Uuid::new_v4(),
        email: Some(email.to_owned()),
        phone: None,
        password_hash,
        display_name: "Tài khoản demo".to_owned(),
        email_verified_at: Some(now),
        phone_verified_at: None,
        platform_role: None,
        status: "active".to_owned(),
        created_at: now,
    };
    let user = match state.store.create_user(user).await {
        Ok(user) => user,
        Err(error) => {
            tracing::warn!(%error, "demo seed user creation failed");
            return;
        }
    };
    let organization = Organization {
        id: uuid::Uuid::new_v4(),
        name: "Studio Demo".to_owned(),
        slug: "studio-demo".to_owned(),
        kind: "studio".to_owned(),
        status: "active".to_owned(),
        created_by: user.id,
        created_at: now,
    };
    let organization = match state.store.create_organization(organization).await {
        Ok(organization) => organization,
        Err(error) => {
            tracing::warn!(%error, "demo seed organization creation failed");
            return;
        }
    };
    let branch = Branch {
        id: uuid::Uuid::new_v4(),
        organization_id: organization.id,
        name: "Chi nhánh chính".to_owned(),
        address: None,
        province_code: None,
        phone: None,
        is_primary: true,
        created_at: now,
    };
    let branch = match state.store.create_branch(branch).await {
        Ok(branch) => branch,
        Err(error) => {
            tracing::warn!(%error, "demo seed branch creation failed");
            return;
        }
    };
    let membership = Membership {
        id: uuid::Uuid::new_v4(),
        organization_id: organization.id,
        user_id: user.id,
        role: "VENDOR_OWNER".to_owned(),
        branch_id: Some(branch.id),
        status: "active".to_owned(),
        created_at: now,
    };
    if let Err(error) = state.store.create_membership(membership).await {
        tracing::warn!(%error, "demo seed membership creation failed");
        return;
    }
    tracing::warn!(
        email,
        "demo seed created (in-memory only): login demo@weddinghub.local / Demo1234"
    );
}
