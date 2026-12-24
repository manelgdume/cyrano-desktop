use crate::ipc::IpcError;
use crate::response::ListCatalogCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::plugins::ListCatalogUseCase;
use tauri::State;

#[tauri::command]
pub fn list_catalog_command(
    list_catalog: State<'_, ListCatalogUseCase>,
) -> Result<ListCatalogCommandResponse, IpcError> {
    Ok(list_catalog.execute().into())
}

#[cfg(test)]
#[path = "list_catalog_command_tests.rs"]
mod tests;
