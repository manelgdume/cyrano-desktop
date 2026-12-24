//! Providers, API keys and models.

use super::base::Core;
use cyrano_application::services::{
    BuildProviderConfigService, BuildProviderConfigServiceDeps, ClearProviderKeyService,
    ClearProviderKeyServiceDeps, ListAllModelsService, ListAllModelsServiceDeps, ListProviderSpecsService,
    ListVisibleModelsService, ListVisibleModelsServiceDeps, ReadProviderKeyService,
    ReadProviderKeyServiceDeps, ResolveProviderConfigService, ResolveProviderConfigServiceDeps,
    StoreProviderKeyService, StoreProviderKeyServiceDeps,
};
use cyrano_application::use_cases::providers;
use cyrano_infrastructure::adapters::providers::HttpLocalServersAdapter;
use std::sync::Arc;
use tauri::{AppHandle, Manager, Runtime};

pub(super) struct ProvidersWiring {
    pub specs: Arc<ListProviderSpecsService>,
    pub read_key: Arc<ReadProviderKeyService>,
    pub store_key: Arc<StoreProviderKeyService>,
    pub clear_key: Arc<ClearProviderKeyService>,
    pub all_models: Arc<ListAllModelsService>,
    pub visible_models: Arc<ListVisibleModelsService>,
    pub provider_config: Arc<ResolveProviderConfigService>,
}

impl ProvidersWiring {
    pub(super) fn new(core: &Core) -> Self {
        let read_key = Arc::new(ReadProviderKeyService::new(ReadProviderKeyServiceDeps {
            secrets: core.repositories.secrets.clone(),
        }));
        let specs = Arc::new(ListProviderSpecsService::new());
        let build = Arc::new(BuildProviderConfigService::new(BuildProviderConfigServiceDeps {
            keys: read_key.clone(),
        }));
        let all_models = Arc::new(ListAllModelsService::new(ListAllModelsServiceDeps {
            settings: core.repositories.settings.clone(),
            specs: specs.clone(),
            keys: read_key.clone(),
            build: build.clone(),
            list_models: core.llm.clone(),
            cached: core.repositories.cached_models.clone(),
            clock: core.clock.clone(),
        }));
        Self {
            visible_models: Arc::new(ListVisibleModelsService::new(ListVisibleModelsServiceDeps {
                settings: core.repositories.settings.clone(),
                all: all_models.clone(),
            })),
            provider_config: Arc::new(ResolveProviderConfigService::new(
                ResolveProviderConfigServiceDeps {
                    settings: core.repositories.settings.clone(),
                    specs: specs.clone(),
                    build,
                },
            )),
            store_key: Arc::new(StoreProviderKeyService::new(StoreProviderKeyServiceDeps {
                secrets: core.repositories.secrets.clone(),
                cached: core.repositories.cached_models.clone(),
            })),
            clear_key: Arc::new(ClearProviderKeyService::new(ClearProviderKeyServiceDeps {
                secrets: core.repositories.secrets.clone(),
                cached: core.repositories.cached_models.clone(),
            })),
            specs,
            read_key,
            all_models,
        }
    }

    pub(super) fn register<R: Runtime>(&self, app: &AppHandle<R>, core: &Core) {
        self.register_providers(app, core);
        self.register_models(app, core);
    }

    /// Providers, their keys and the endpoints the user adds.
    fn register_providers<R: Runtime>(&self, app: &AppHandle<R>, core: &Core) {
        app.manage(providers::ListProvidersUseCase::new(
            providers::ListProvidersUseCaseDeps {
                settings: core.repositories.settings.clone(),
                specs: self.specs.clone(),
                keys: self.read_key.clone(),
            },
        ));
        app.manage(providers::SaveProviderKeyUseCase::new(
            providers::SaveProviderKeyUseCaseDeps {
                store: self.store_key.clone(),
            },
        ));
        app.manage(providers::DeleteProviderKeyUseCase::new(
            providers::DeleteProviderKeyUseCaseDeps {
                delete: self.clear_key.clone(),
            },
        ));
        app.manage(providers::TestProviderUseCase::new(
            providers::TestProviderUseCaseDeps {
                config: self.provider_config.clone(),
                test: core.llm.clone(),
            },
        ));
        app.manage(providers::CreateCustomEndpointUseCase::new(
            providers::CreateCustomEndpointUseCaseDeps {
                settings: core.repositories.settings.clone(),
                store_key: self.store_key.clone(),
                delete_key: self.clear_key.clone(),
                cached: core.repositories.cached_models.clone(),
                ids: core.ids.clone(),
            },
        ));
        app.manage(providers::DeleteCustomEndpointUseCase::new(
            providers::DeleteCustomEndpointUseCaseDeps {
                settings: core.repositories.settings.clone(),
                delete_key: self.clear_key.clone(),
                cached: core.repositories.cached_models.clone(),
            },
        ));
    }

    fn register_models<R: Runtime>(&self, app: &AppHandle<R>, core: &Core) {
        app.manage(providers::ListModelsUseCase::new(
            providers::ListModelsUseCaseDeps {
                all: self.all_models.clone(),
                visible: self.visible_models.clone(),
                cached: core.repositories.cached_models.clone(),
            },
        ));
        app.manage(providers::ScanLocalServersUseCase::new(
            providers::ScanLocalServersUseCaseDeps {
                probe: Arc::new(HttpLocalServersAdapter::new()),
                settings: core.repositories.settings.clone(),
                cached: core.repositories.cached_models.clone(),
            },
        ));
    }
}
