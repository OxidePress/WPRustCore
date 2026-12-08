use std::path::Path;
use std::sync::Arc;

use minijinja::{AutoEscape, Environment};
use serde::Serialize;

use crate::{context::TemplateContext, error::ThemeError};

/// Server-side template engine backed by MiniJinja.
/// Replaces WordPress's PHP theme rendering with deterministic, safe templates.
#[derive(Clone)]
pub struct ThemeEngine {
    env: Arc<Environment<'static>>,
}

impl ThemeEngine {
    /// Loads templates from a filesystem directory. Templates are read at startup.
    pub fn from_dir(template_dir: impl AsRef<Path>) -> Result<Self, ThemeError> {
        let mut env = Environment::new();
        env.set_auto_escape_callback(|name| {
            if name.ends_with(".html") || name.ends_with(".htm") || name.ends_with(".xml") {
                AutoEscape::Html
            } else {
                AutoEscape::None
            }
        });
        let dir = template_dir.as_ref().to_path_buf();
        env.set_loader(move |name| {
            let path = dir.join(name);
            match std::fs::read_to_string(&path) {
                Ok(content) => Ok(Some(content)),
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(err) => Err(minijinja::Error::new(
                    minijinja::ErrorKind::InvalidOperation,
                    format!("failed to read template {}: {err}", path.display()),
                )),
            }
        });
        Ok(Self { env: Arc::new(env) })
    }

    /// Creates an engine with built-in default templates (no filesystem needed).
    pub fn with_builtins() -> Result<Self, ThemeError> {
        let mut env = Environment::new();
        env.set_auto_escape_callback(|name| {
            if name.ends_with(".html") || name.ends_with(".htm") || name.ends_with(".xml") {
                AutoEscape::Html
            } else {
                AutoEscape::None
            }
        });
        env.add_template("base.html", include_str!("../templates/base.html"))?;
        env.add_template("index.html", include_str!("../templates/index.html"))?;
        env.add_template("single.html", include_str!("../templates/single.html"))?;
        env.add_template("404.html", include_str!("../templates/404.html"))?;
        Ok(Self { env: Arc::new(env) })
    }

    pub fn render(&self, template_name: &str, ctx: &TemplateContext) -> Result<String, ThemeError> {
        let tmpl = self.env.get_template(template_name)?;
        let rendered = tmpl.render(ctx)?;
        Ok(rendered)
    }

    pub fn render_value<T: Serialize>(&self, template_name: &str, ctx: &T) -> Result<String, ThemeError> {
        let tmpl = self.env.get_template(template_name)?;
        let rendered = tmpl.render(ctx)?;
        Ok(rendered)
    }

    /// Renders a raw template string (useful for previews/tests; not cached).
    pub fn render_str<T: Serialize>(&self, source: &str, ctx: &T) -> Result<String, ThemeError> {
        let rendered = self.env.render_str(source, ctx)?;
        Ok(rendered)
    }
}

impl std::fmt::Debug for ThemeEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ThemeEngine").finish_non_exhaustive()
    }
}
