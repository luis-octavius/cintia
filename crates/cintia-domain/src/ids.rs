use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Macro to generate strongly-typed UUID newtype wrappers.
/// Prevents mixing IDs across different domain entities at compile time.
macro_rules! define_id {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub Uuid);

        impl $name {
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }

            pub fn from_uuid(id: Uuid) -> Self {
                Self(id)
            }

            pub fn as_uuid(&self) -> Uuid {
                self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}

define_id!(UserId);
define_id!(InboxItemId);
define_id!(TaskId);
define_id!(NoteId);
define_id!(StudyNodeId);
define_id!(PomodoroSessionId);
