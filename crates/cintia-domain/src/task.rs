use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::content::ContentFormat;
use crate::error::DomainError;
use crate::ids::{PomodoroSessionId, TaskId, UserId};

/// Supported Pomodoro session presets (25 or 50 minutes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PomodoroPreset {
    Minutes25,
    Minutes50,
}

impl PomodoroPreset {
    pub fn minutes(self) -> u32 {
        match self {
            Self::Minutes25 => 25,
            Self::Minutes50 => 50,
        }
    }

    pub fn seconds(self) -> u64 {
        u64::from(self.minutes()) * 60
    }
}

/// A recorded Pomodoro focus session attached to a task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PomodoroSession {
    pub id: PomodoroSessionId,
    pub user_id: UserId,
    pub task_id: TaskId,
    pub preset: PomodoroPreset,
    pub elapsed_seconds: u64,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}

impl PomodoroSession {
    pub fn start(
        user_id: UserId,
        task_id: TaskId,
        preset: PomodoroPreset,
        started_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id: PomodoroSessionId::new(),
            user_id,
            task_id,
            preset,
            elapsed_seconds: 0,
            started_at,
            ended_at: None,
        }
    }

    pub fn finish(&mut self, elapsed_seconds: u64, ended_at: DateTime<Utc>) {
        self.elapsed_seconds = elapsed_seconds;
        self.ended_at = Some(ended_at);
    }
}

/// A task or subtask owned by a user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub user_id: UserId,
    pub parent_id: Option<TaskId>,
    pub title: String,
    pub body_content: String,
    pub format: ContentFormat,
    pub is_today: bool,
    pub is_completed: bool,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl Task {
    pub fn new(
        user_id: UserId,
        title: impl Into<String>,
        parent_id: Option<TaskId>,
        is_today: bool,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(DomainError::EmptyTitle);
        }

        let id = TaskId::new();
        if parent_id == Some(id) {
            return Err(DomainError::TaskSelfParent);
        }

        Ok(Self {
            id,
            user_id,
            parent_id,
            title,
            body_content: String::new(),
            format: ContentFormat::Org,
            is_today,
            is_completed: false,
            completed_at: None,
            created_at: now,
        })
    }

    pub fn complete(&mut self, now: DateTime<Utc>) {
        self.is_completed = true;
        self.completed_at = Some(now);
    }

    pub fn reopen(&mut self) {
        self.is_completed = false;
        self.completed_at = None;
    }
}

/// Computes total focused seconds for `root_task_id`, including all descendant subtasks.
/// Guards against cycles in `parent_id` links using a visited set.
pub fn total_focus_seconds(
    root_task_id: TaskId,
    tasks: &[Task],
    sessions: &[PomodoroSession],
) -> u64 {
    let mut children_by_parent: HashMap<TaskId, Vec<TaskId>> = HashMap::new();
    for task in tasks {
        if let Some(parent_id) = task.parent_id {
            children_by_parent
                .entry(parent_id)
                .or_default()
                .push(task.id);
        }
    }

    let mut subtree_ids = HashSet::new();
    let mut stack = vec![root_task_id];
    while let Some(current) = stack.pop() {
        if subtree_ids.insert(current)
            && let Some(children) = children_by_parent.get(&current)
        {
            stack.extend(children.iter().copied());
        }
    }

    sessions
        .iter()
        .filter(|s| subtree_ids.contains(&s.task_id))
        .map(|s| s.elapsed_seconds)
        .sum()
}
