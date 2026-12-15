use serde::{Deserialize, Serialize};

use crate::ids::{InboxItemId, NoteId, StudyNodeId, TaskId};

/// Supported text formats for notes, study documents, and imports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ContentFormat {
    #[default]
    Org,
    Markdown,
    Html,
    PlainText,
}

/// Identifies which domain entity is currently opened in an editor buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum BufferTarget {
    Note(NoteId),
    StudyDoc(StudyNodeId),
    Task(TaskId),
    Inbox(InboxItemId),
}

/// Represents an open editor buffer in the Emacs/Org-inspired UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Buffer {
    pub target: BufferTarget,
    pub title: String,
    pub content: String,
    pub format: ContentFormat,
    pub is_dirty: bool,
}

impl Buffer {
    pub fn new(
        target: BufferTarget,
        title: impl Into<String>,
        content: impl Into<String>,
        format: ContentFormat,
    ) -> Self {
        Self {
            target,
            title: title.into(),
            content: content.into(),
            format,
            is_dirty: false,
        }
    }

    /// Updates buffer text and marks it as modified (dirty).
    pub fn update_content(&mut self, new_content: impl Into<String>) {
        self.content = new_content.into();
        self.is_dirty = true;
    }

    /// Marks the buffer as persisted.
    pub fn mark_saved(&mut self) {
        self.is_dirty = false;
    }
}
