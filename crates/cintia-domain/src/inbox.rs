use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::content::ContentFormat;
use crate::error::DomainError;
use crate::ids::{InboxItemId, UserId};
use crate::note::Note;
use crate::task::Task;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum InboxStatus {
    #[default]
    Pending,
    ConvertedToTask,
    ConvertedToNote,
    Archived,
}

/// Quick-capture item created in the Inbox ("O que você está pensando?").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InboxItem {
    pub id: InboxItemId,
    pub user_id: UserId,
    pub content: String,
    pub status: InboxStatus,
    pub created_at: DateTime<Utc>,
}

impl InboxItem {
    pub fn new(
        user_id: UserId,
        content: impl Into<String>,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let content = content.into();
        if content.trim().is_empty() {
            return Err(DomainError::EmptyContent);
        }

        Ok(Self {
            id: InboxItemId::new(),
            user_id,
            content,
            status: InboxStatus::Pending,
            created_at: now,
        })
    }

    /// Converts this pending inbox item into a Task.
    pub fn convert_to_task(
        &mut self,
        is_today: bool,
        now: DateTime<Utc>,
    ) -> Result<Task, DomainError> {
        if self.status != InboxStatus::Pending {
            return Err(DomainError::InboxItemAlreadyProcessed);
        }

        let task = Task::new(self.user_id, self.content.trim(), None, is_today, now)?;
        self.status = InboxStatus::ConvertedToTask;
        Ok(task)
    }

    /// Converts this pending inbox item into a Note.
    pub fn convert_to_note(
        &mut self,
        title: impl Into<String>,
        format: ContentFormat,
        now: DateTime<Utc>,
    ) -> Result<Note, DomainError> {
        if self.status != InboxStatus::Pending {
            return Err(DomainError::InboxItemAlreadyProcessed);
        }

        let note = Note::new(self.user_id, title, self.content.clone(), format, None, now)?;
        self.status = InboxStatus::ConvertedToNote;
        Ok(note)
    }
}
