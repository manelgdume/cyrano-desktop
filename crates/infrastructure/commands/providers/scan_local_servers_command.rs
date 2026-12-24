use crate::ipc::IpcError;
use crate::response::ScanLocalServersCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::providers::ScanLocalServersUseCase;
use tauri::State;

#[tauri::command]
pub async fn scan_local_servers_command(
    scan_local_servers: State<'_, ScanLocalServersUseCase>,
) -> Result<ScanLocalServersCommandResponse, IpcError> {
    let response = scan_local_servers.execute().await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "scan_local_servers_command_tests.rs"]
mod tests;
