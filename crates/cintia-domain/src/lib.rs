pub mod content;
pub mod error;
pub mod ids;
pub mod inbox;
pub mod note;
pub mod ports;
pub mod study;
pub mod task;
pub mod user;

pub use content::{Buffer, BufferTarget, ContentFormat};
pub use error::DomainError;
pub use ids::{InboxItemId, NoteId, PomodoroSessionId, StudyNodeId, TaskId, UserId};
pub use inbox::{InboxItem, InboxStatus};
pub use note::Note;
pub use study::{StudyNode, StudyNodeKind};
pub use task::{PomodoroPreset, PomodoroSession, Task, total_focus_seconds};
pub use user::User;

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::*;

    #[test]
    fn inbox_item_converts_to_task_once() {
        let user_id = UserId::new();
        let now = Utc::now();
        let mut item = InboxItem::new(user_id, "Estudar ownership em Rust", now).unwrap();

        let task = item.convert_to_task(true, now).unwrap();
        assert_eq!(task.title, "Estudar ownership em Rust");
        assert!(task.is_today);
        assert_eq!(item.status, InboxStatus::ConvertedToTask);

        let second_attempt = item.convert_to_note("Nota", ContentFormat::Org, now);
        assert_eq!(second_attempt, Err(DomainError::InboxItemAlreadyProcessed));
    }

    #[test]
    fn subtask_pomodoro_rolls_up_to_parent_task() {
        let user_id = UserId::new();
        let now = Utc::now();

        let parent = Task::new(user_id, "Aprender Rust", None, true, now).unwrap();
        let child = Task::new(
            user_id,
            "Ler capítulo sobre Traits",
            Some(parent.id),
            true,
            now,
        )
        .unwrap();
        let grandchild =
            Task::new(user_id, "Fazer exercícios", Some(child.id), false, now).unwrap();
        let unrelated = Task::new(user_id, "Outra tarefa", None, false, now).unwrap();

        let mut s1 = PomodoroSession::start(user_id, parent.id, PomodoroPreset::Minutes25, now);
        s1.finish(1500, now);

        let mut s2 = PomodoroSession::start(user_id, child.id, PomodoroPreset::Minutes50, now);
        s2.finish(3000, now);

        let mut s3 = PomodoroSession::start(user_id, grandchild.id, PomodoroPreset::Minutes25, now);
        s3.finish(600, now);

        let mut s4 = PomodoroSession::start(user_id, unrelated.id, PomodoroPreset::Minutes25, now);
        s4.finish(900, now);

        let tasks = [parent.clone(), child, grandchild, unrelated];
        let sessions = [s1, s2, s3, s4];

        assert_eq!(total_focus_seconds(parent.id, &tasks, &sessions), 5100);
    }

    #[test]
    fn study_folder_rejects_text_content() {
        let user_id = UserId::new();
        let mut folder = StudyNode::new_folder(user_id, None, "Rust", 0).unwrap();

        assert_eq!(
            folder.update_content("* Conteúdo"),
            Err(DomainError::FolderCannotHaveContent)
        );
    }

    #[test]
    fn buffer_tracks_dirty_state() {
        let mut buffer = Buffer::new(
            BufferTarget::Note(NoteId::new()),
            "Ideias",
            "* Inicial",
            ContentFormat::Org,
        );
        assert!(!buffer.is_dirty);

        buffer.update_content("* Editado");
        assert!(buffer.is_dirty);

        buffer.mark_saved();
        assert!(!buffer.is_dirty);
    }
}
