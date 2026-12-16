use std::future::Future;

use crate::error::DomainError;
use crate::ids::{InboxItemId, NoteId, PomodoroSessionId, StudyNodeId, TaskId, UserId};
use crate::inbox::InboxItem;
use crate::note::Note;
use crate::study::StudyNode;
use crate::task::{PomodoroSession, Task};
use crate::user::User;

/// Outbound ports (Hexagonal Architecture) implemented by `cintia-backend` infrastructure.
#[allow(async_fn_in_trait)]
pub trait InboxRepository {
    fn list_by_user(
        &self,
        user_id: UserId,
    ) -> impl Future<Output = Result<Vec<InboxItem>, DomainError>> + Send;
    fn find_by_id(
        &self,
        user_id: UserId,
        id: InboxItemId,
    ) -> impl Future<Output = Result<Option<InboxItem>, DomainError>> + Send;
    fn save(&self, item: &InboxItem) -> impl Future<Output = Result<(), DomainError>> + Send;
    fn delete(
        &self,
        user_id: UserId,
        id: InboxItemId,
    ) -> impl Future<Output = Result<(), DomainError>> + Send;
}

#[allow(async_fn_in_trait)]
pub trait TaskRepository {
    fn list_by_user(
        &self,
        user_id: UserId,
    ) -> impl Future<Output = Result<Vec<Task>, DomainError>> + Send;
    fn find_by_id(
        &self,
        user_id: UserId,
        id: TaskId,
    ) -> impl Future<Output = Result<Option<Task>, DomainError>> + Send;
    fn save(&self, task: &Task) -> impl Future<Output = Result<(), DomainError>> + Send;
    fn delete(
        &self,
        user_id: UserId,
        id: TaskId,
    ) -> impl Future<Output = Result<(), DomainError>> + Send;
}

#[allow(async_fn_in_trait)]
pub trait PomodoroRepository {
    fn list_by_user(
        &self,
        user_id: UserId,
    ) -> impl Future<Output = Result<Vec<PomodoroSession>, DomainError>> + Send;
    fn find_by_id(
        &self,
        user_id: UserId,
        id: PomodoroSessionId,
    ) -> impl Future<Output = Result<Option<PomodoroSession>, DomainError>> + Send;
    fn save(
        &self,
        session: &PomodoroSession,
    ) -> impl Future<Output = Result<(), DomainError>> + Send;
}

#[allow(async_fn_in_trait)]
pub trait NoteRepository {
    fn list_by_user(
        &self,
        user_id: UserId,
    ) -> impl Future<Output = Result<Vec<Note>, DomainError>> + Send;
    fn find_by_id(
        &self,
        user_id: UserId,
        id: NoteId,
    ) -> impl Future<Output = Result<Option<Note>, DomainError>> + Send;
    fn save(&self, note: &Note) -> impl Future<Output = Result<(), DomainError>> + Send;
    fn delete(
        &self,
        user_id: UserId,
        id: NoteId,
    ) -> impl Future<Output = Result<(), DomainError>> + Send;
}

#[allow(async_fn_in_trait)]
pub trait StudyRepository {
    fn list_by_user(
        &self,
        user_id: UserId,
    ) -> impl Future<Output = Result<Vec<StudyNode>, DomainError>> + Send;
    fn find_by_id(
        &self,
        user_id: UserId,
        id: StudyNodeId,
    ) -> impl Future<Output = Result<Option<StudyNode>, DomainError>> + Send;
    fn save(&self, node: &StudyNode) -> impl Future<Output = Result<(), DomainError>> + Send;
    fn delete(
        &self,
        user_id: UserId,
        id: StudyNodeId,
    ) -> impl Future<Output = Result<(), DomainError>> + Send;
}

#[allow(async_fn_in_trait)]
pub trait UserRepository {
    fn find_by_id(
        &self,
        id: UserId,
    ) -> impl Future<Output = Result<Option<User>, DomainError>> + Send;
    fn find_by_email(
        &self,
        email: &str,
    ) -> impl Future<Output = Result<Option<User>, DomainError>> + Send;
}
