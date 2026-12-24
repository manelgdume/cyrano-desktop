use crate::value_objects::DomainEvent;

/// Output towards the UI.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait EmitEvent: Send + Sync {
    fn execute(&self, event: DomainEvent);
}
