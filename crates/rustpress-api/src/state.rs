use std::sync::Arc;

use rustpress_core::ports::{PostRepository, UserRepository};
use rustpress_hooks::HookRegistry;
use rustpress_theme::{SiteContext, ThemeEngine};
use rustpress_wasm::PluginRuntime;

use crate::auth::JwtConfig;

#[derive(Clone)]
pub struct AppState {
    pub posts: Arc<dyn PostRepository>,
    pub users: Arc<dyn UserRepository>,
    pub jwt: Arc<JwtConfig>,
    pub theme: Arc<ThemeEngine>,
    pub site: SiteContext,
    pub plugins: Arc<PluginRuntime>,
    pub hooks: Arc<HookRegistry>,
}

impl AppState {
    pub fn new(
        posts: Arc<dyn PostRepository>,
        users: Arc<dyn UserRepository>,
        jwt: JwtConfig,
        theme: ThemeEngine,
        site: SiteContext,
        plugins: PluginRuntime,
        hooks: Arc<HookRegistry>,
    ) -> Self {
        Self {
            posts,
            users,
            jwt: Arc::new(jwt),
            theme: Arc::new(theme),
            site,
            plugins: Arc::new(plugins),
            hooks,
        }
    }
}
