use super::builtin_hooks::BuiltinHooks;
use super::builtin_skills::BuiltinSkills;
use super::popular_servers::PopularServers;
use cyrano_domain::entities::CatalogEntry;
use cyrano_domain::ports::ListCuratedPlugins;

/// The plugins that come listed with the app.
#[derive(Default)]
pub struct CuratedPluginsAdapter;

impl CuratedPluginsAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl ListCuratedPlugins for CuratedPluginsAdapter {
    fn execute(&self) -> Vec<CatalogEntry> {
        let mut entries = PopularServers::entries();
        entries.extend(BuiltinSkills::entries());
        entries.extend(BuiltinHooks::entries());
        entries
    }
}

#[cfg(test)]
#[path = "curated_plugins_adapter_tests.rs"]
mod tests;
