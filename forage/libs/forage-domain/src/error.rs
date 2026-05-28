use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("invalid pattern set: {0}")]
    InvalidPatternSet(String),
}
