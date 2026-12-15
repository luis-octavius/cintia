use serde::{Deserialize, Serialize};

use crate::content::ContentFormat;
use crate::error::DomainError;
use crate::ids::{StudyNodeId, UserId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StudyNodeKind {
    Folder,
    Document,
}

/// Hierarchical node in the Study section (e.g., folder "rust" -> document "types").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudyNode {
    pub id: StudyNodeId,
    pub user_id: UserId,
    pub parent_id: Option<StudyNodeId>,
    pub title: String,
    pub kind: StudyNodeKind,
    pub content: Option<String>,
    pub format: ContentFormat,
    pub sort_order: i32,
}

impl StudyNode {
    pub fn new_folder(
        user_id: UserId,
        parent_id: Option<StudyNodeId>,
        title: impl Into<String>,
        sort_order: i32,
    ) -> Result<Self, DomainError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(DomainError::EmptyTitle);
        }

        Ok(Self {
            id: StudyNodeId::new(),
            user_id,
            parent_id,
            title,
            kind: StudyNodeKind::Folder,
            content: None,
            format: ContentFormat::Org,
            sort_order,
        })
    }

    pub fn new_document(
        user_id: UserId,
        parent_id: Option<StudyNodeId>,
        title: impl Into<String>,
        content: impl Into<String>,
        format: ContentFormat,
        sort_order: i32,
    ) -> Result<Self, DomainError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(DomainError::EmptyTitle);
        }

        Ok(Self {
            id: StudyNodeId::new(),
            user_id,
            parent_id,
            title,
            kind: StudyNodeKind::Document,
            content: Some(content.into()),
            format,
            sort_order,
        })
    }

    pub fn update_content(&mut self, new_content: impl Into<String>) -> Result<(), DomainError> {
        if self.kind == StudyNodeKind::Folder {
            return Err(DomainError::FolderCannotHaveContent);
        }
        self.content = Some(new_content.into());
        Ok(())
    }
}
