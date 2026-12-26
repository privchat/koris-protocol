//! Koris v1 msgtrans payloads. No storage or transport dependencies.
use serde::{Deserialize, Serialize};
use serde_json::Value;
pub const LIMIT: usize = 1024 * 1024;
/// Local command adapter. Never serialize a credential-bearing envelope.
pub struct Command {
    pub op: String,
    pub body: Value,
    pub token: Option<String>,
}
#[derive(Serialize, Deserialize)]
pub struct Error {
    pub code: i32,
    pub message: String,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reply {
    Result(Value),
    Error(Error),
}

impl Reply {
    pub fn too_large(kind: &str) -> Self {
        Self::Error(Error {
            code: 8,
            message: format!("{kind} too large"),
        })
    }
}

mod binary;
mod fields;
pub use binary::*;

impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KorisError")
            .field("code", &self.code)
            .finish_non_exhaustive()
    }
}
impl std::fmt::Debug for Reply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Result(_) => f.write_str("Result([redacted])"),
            Self::Error(e) => e.fmt(f),
        }
    }
}
