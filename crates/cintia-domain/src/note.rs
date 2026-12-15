use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::content::ContentFormat;
use crate::error::DomainError;
use crate::ids::{NoteId, TaskId, UserId};

/// A user note, optionally linked to a specific task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: NoteId,
    pub user_id: UserId,
    pub task_id: Option<TaskId>,
    pub title: String,
    pub content: String,
    pub format: ContentFormat,
    pub updated_at: DateTime<Utc>,
}

impl Note {
    pub fn new(
        user_id: UserId,
        title: impl Into<String>,
        content: impl Into<String>,
        format: ContentFormat,
        task_id: Option<TaskId>,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(DomainError::EmptyTitle);
        }

        Ok(Self {
            id: NoteId::new(),
            user_id,
            task_id,
            title,
            content: content.into(),
            format,
            updated_at: now,
        })
    }
}
