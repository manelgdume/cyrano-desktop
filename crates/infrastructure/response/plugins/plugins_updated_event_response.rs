use tauri_specta::Event;

/// Plugins were installed, removed, toggled or reconnected. It carries no data.
#[derive(Debug, Clone, serde::Serialize, specta::Type, Event)]
pub struct PluginsUpdatedEventResponse;
