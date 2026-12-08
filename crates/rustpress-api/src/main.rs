mod app;
mod auth;
mod dto;
mod error;
mod routes;
mod state;

#[cfg(test)]
mod api_tests;

use std::sync::Arc;

use anyhow::Context;
use rustpress_db::{run_migrations, DbPool, SqlxPostRepository};
use rustpress_hooks::HookRegistry;
use rustpress_theme::{SiteContext, ThemeEngine};
use rustpress_wasm::PluginRuntime;
use tracing_subscriber::EnvFilter;

use crate::{auth::JwtConfig, state::AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/rustpress".to_string());
    let pool = DbPool::connect(&database_url).await.context("connect database")?;
    run_migrations(&pool).await.context("run migrations")?;

    let posts = Arc::new(SqlxPostRepository::new(pool.clone()));
    let users = Arc::new(rustpress_db::repositories::users::SqlxUserRepository::new(pool));

    let theme = match std::env::var("RUSTPRESS_THEME_DIR") {
        Ok(dir) => ThemeEngine::from_dir(dir).context("load theme templates")?,
        Err(_) => ThemeEngine::with_builtins().context("load builtin templates")?,
    };
    let site = SiteContext {
        name: std::env::var("RUSTPRESS_SITE_NAME").unwrap_or_else(|_| "WPRustCore".to_string()),
        description: std::env::var("RUSTPRESS_SITE_DESCRIPTION")
            .unwrap_or_else(|_| "A fast WordPress-compatible core in Rust".to_string()),
        url: std::env::var("RUSTPRESS_SITE_URL").unwrap_or_else(|_| "/".to_string()),
    };

    let plugins_dir =
        std::env::var("RUSTPRESS_PLUGINS_DIR").unwrap_or_else(|_| "./plugins".to_string());
    let plugins = PluginRuntime::load_dir(&plugins_dir).context("load wasm plugins")?;
    tracing::info!(dir = %plugins_dir, count = plugins.plugin_names().len(), "plugins loaded");

    let hooks = HookRegistry::new();
    let state = AppState::new(posts, users, JwtConfig::from_env(), theme, site, plugins, hooks);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    tracing::info!("rustpress-api listening on {}", listener.local_addr()?);
    axum::serve(listener, app::app(state)).await?;
    Ok(())
}
