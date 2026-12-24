//! What the calls to the models cost.

use super::base::Core;
use super::providers::ProvidersWiring;
use cyrano_application::services::{
    FindModelPriceService, FindModelPriceServiceDeps, RecordUsageService, RecordUsageServiceDeps,
};
use cyrano_application::use_cases::usage;
use cyrano_infrastructure::adapters::usage::{ModelsDevPricesAdapter, ModelsDevPricesAdapterDeps};
use cyrano_infrastructure::clients::models_dev::ModelsDevClient;
use std::sync::Arc;
use tauri::{AppHandle, Manager, Runtime};

pub(super) struct UsageWiring;

impl UsageWiring {
    pub(super) fn record_usage(core: &Core) -> Arc<RecordUsageService> {
        let prices = Arc::new(ModelsDevPricesAdapter::new(ModelsDevPricesAdapterDeps {
            models_dev: Arc::new(ModelsDevClient::new(ModelsDevClient::URL)),
        }));
        Arc::new(RecordUsageService::new(RecordUsageServiceDeps {
            ledger: core.repositories.usage.clone(),
            find_price: Arc::new(FindModelPriceService::new(FindModelPriceServiceDeps {
                list: core.repositories.price_list.clone(),
                bundled: prices.clone(),
                fetch: prices,
                clock: core.clock.clone(),
            })),
            ids: core.ids.clone(),
            clock: core.clock.clone(),
        }))
    }

    pub(super) fn register<R: Runtime>(app: &AppHandle<R>, core: &Core, providers: &ProvidersWiring) {
        app.manage(usage::GetUsageUseCase::new(usage::GetUsageUseCaseDeps {
            ledger: core.repositories.usage.clone(),
            settings: core.repositories.settings.clone(),
            specs: providers.specs.clone(),
            clock: core.clock.clone(),
        }));
    }
}
