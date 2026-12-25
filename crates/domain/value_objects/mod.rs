//! Value objects: everything the domain works with that is not an entity, one per file,
//! grouped by domain. Each is an immutable value compared by what it holds, with its own `impl`.
//! Closed sets and values with variants are Rust enums, so matches stay exhaustive; the rest
//! are structs. Closed sets are stored and sent as their `as_str` text.

pub mod agents;
pub mod events;
pub mod git;
pub mod permissions;
pub mod plugins;
pub mod process;
pub mod providers;
pub mod sessions;
pub mod settings;
pub mod tools;
pub mod usage;

pub use agents::*;
pub use events::*;
pub use git::*;
pub use permissions::*;
pub use plugins::*;
pub use process::*;
pub use providers::*;
pub use sessions::*;
pub use settings::*;
pub use tools::*;
pub use usage::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_as_text() {
        let json = serde_json::to_string(&ToolCallStatus::AwaitingPermission).unwrap();
        assert_eq!(json, "\"awaiting_permission\"");
        assert_eq!(
            serde_json::from_str::<ToolCallStatus>(&json).unwrap(),
            ToolCallStatus::AwaitingPermission
        );
        assert_eq!(
            ToolCallStatus::parse("awaiting_permission"),
            Some(ToolCallStatus::AwaitingPermission)
        );
    }

    #[test]
    fn a_stored_name_that_does_not_exist_is_refused() {
        let error = serde_json::from_str::<Theme>("\"Neon\"").unwrap_err();
        assert!(error.to_string().contains("Neon"), "{error}");
    }

    #[test]
    fn effort_levels_are_ordered() {
        assert_eq!(Effort::ALL.len(), 7);
        assert!(Effort::Max.rank() > Effort::Low.rank());
    }
}
