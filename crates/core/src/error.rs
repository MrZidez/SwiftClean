use serde::{Deserialize, Serialize};
use std::fmt;

/// Error type returned to the frontend. `code` is an i18n key (`err.*`); the
/// frontend translates it and falls back to `message`/`detail` when no
/// translation exists.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppError {
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl AppError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self { code: code.to_string(), message: Some(message.into()), detail: None }
    }

    /// An error that carries only a translation key.
    pub fn code(code: &str) -> Self {
        Self { code: code.to_string(), message: None, detail: None }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        let d = detail.into();
        if !d.trim().is_empty() {
            self.detail = Some(d);
        }
        self
    }

    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.message, &self.detail) {
            (Some(m), Some(d)) => write!(f, "{}: {} ({})", self.code, m, d),
            (Some(m), None) => write!(f, "{}: {}", self.code, m),
            (None, Some(d)) => write!(f, "{}: {}", self.code, d),
            (None, None) => write!(f, "{}", self.code),
        }
    }
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        Self::new("err.io", e.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        Self::new("err.parse", e.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
