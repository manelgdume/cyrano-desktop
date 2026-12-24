use crate::ipc::IpcError;
use crate::response::ListInboxCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::ListInboxUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_inbox_command(
    list_inbox: State<'_, ListInboxUseCase>,
) -> Result<ListInboxCommandResponse, IpcError> {
    let response = list_inbox.execute().await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_inbox_command_tests.rs"]
mod tests;
