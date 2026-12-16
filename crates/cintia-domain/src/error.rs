use thiserror::Error;

/// Errors returned by pure domain operations and validations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("title cannot be empty")]
    EmptyTitle,

    #[error("content cannot be empty")]
    EmptyContent,

    #[error("inbox item has already been processed")]
    InboxItemAlreadyProcessed,

    #[error("task cannot be its own parent")]
    TaskSelfParent,

    #[error("pomodoro elapsed seconds cannot be negative")]
    NegativeDuration,

    #[error("cannot store text content in a study folder")]
    FolderCannotHaveContent,

    #[error("entity not found: {0}")]
    NotFound(String),

    #[error("unauthorized access")]
    Unauthorized,

    #[error("error parsing input")]
    ErrorParsingInput,
}
