use crate::ipc::IpcError;
use crate::request::InstallPluginCommandRequest;
use crate::response::InstallPluginCommandResponse;
use cyrano_application::request::InstallPluginUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::plugins::InstallPluginUseCase;
use tauri::State;

#[tauri::command]
pub async fn install_plugin_command(
    install_plugin: State<'_, InstallPluginUseCase>,
    request: InstallPluginCommandRequest,
) -> Result<InstallPluginCommandResponse, IpcError> {
    let response = install_plugin
        .execute(InstallPluginUseCaseRequest {
            name: request.name,
            description: request.description,
            spec: request.spec.into(),
            source: request.source,
            secrets: request.secrets.into_iter().map(|s| (s.name, s.value)).collect(),
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "install_plugin_command_tests.rs"]
mod tests;
