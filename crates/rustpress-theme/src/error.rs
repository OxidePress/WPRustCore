use thiserror::Error;

#[derive(Debug, Error)]
pub enum ThemeError {
    #[error("template not found: {0}")]
    TemplateNotFound(String),

    #[error("template render error: {0}")]
    Render(String),

    #[error("template syntax error: {0}")]
    Syntax(String),

    #[error("context serialization error: {0}")]
    Context(String),
}

impl From<minijinja::Error> for ThemeError {
    fn from(value: minijinja::Error) -> Self {
        let msg = value.to_string();
        match value.kind() {
            minijinja::ErrorKind::TemplateNotFound => Self::TemplateNotFound(msg),
            minijinja::ErrorKind::SyntaxError | minijinja::ErrorKind::BadInclude => {
                Self::Syntax(msg)
            }
            _ => Self::Render(msg),
        }
    }
}
