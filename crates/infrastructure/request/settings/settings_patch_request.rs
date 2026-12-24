use crate::ipc::IpcError;
use crate::request::{
    parse_model, AgentModesPatchRequest, ChangeRequest, CustomEndpointRequest, EffortRequest,
    LocalServerRequest, PermissionModeRequest, ThemeRequest,
};
use cyrano_domain::entities::SettingsPatch;
use serde::Deserialize;

/// The settings the user changed; every field left out keeps its stored value.
#[derive(Debug, Clone, Default, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase", default)]
pub struct SettingsPatchRequest {
    /// Reset, or a blank name, clears it.
    #[specta(optional)]
    pub profile_name: Option<ChangeRequest<String>>,
    #[specta(optional)]
    pub theme: Option<ThemeRequest>,
    #[specta(optional)]
    pub language: Option<String>,
    /// When agents ask before acting, in every project.
    #[specta(optional)]
    pub permission_mode: Option<PermissionModeRequest>,
    #[specta(optional)]
    pub max_parallel_agents: Option<u8>,
    #[specta(optional)]
    pub worktree_per_agent: Option<bool>,
    /// `provider/model`; reset, or a blank key, goes back to the first available model.
    #[specta(optional)]
    pub default_model: Option<ChangeRequest<String>>,
    #[specta(optional)]
    pub effort: Option<EffortRequest>,
    #[specta(optional)]
    pub hidden_models: Option<Vec<String>>,
    #[specta(optional)]
    pub local_servers: Option<Vec<LocalServerRequest>>,
    #[specta(optional)]
    pub custom_endpoints: Option<Vec<CustomEndpointRequest>>,
    /// The agent modes whose prompt changes.
    #[specta(optional)]
    pub agent_modes: Option<AgentModesPatchRequest>,
}

impl TryFrom<SettingsPatchRequest> for SettingsPatch {
    type Error = IpcError;

    fn try_from(patch: SettingsPatchRequest) -> Result<Self, IpcError> {
        Ok(Self {
            profile_name: ChangeRequest::into_change(patch.profile_name),
            theme: patch.theme.map(Into::into),
            language: patch.language,
            permission_mode: patch.permission_mode.map(Into::into),
            max_parallel_agents: patch.max_parallel_agents,
            worktree_per_agent: patch.worktree_per_agent,
            default_model: ChangeRequest::into_change(patch.default_model)
                .reset_if(String::is_empty)
                .try_map(|key| parse_model(&key))?,
            effort: patch.effort.map(Into::into),
            hidden_models: patch.hidden_models,
            local_servers: patch
                .local_servers
                .map(|servers| servers.into_iter().map(Into::into).collect()),
            custom_endpoints: patch
                .custom_endpoints
                .map(|endpoints| {
                    let endpoints = endpoints.into_iter().map(TryInto::try_into);
                    endpoints.collect::<Result<_, IpcError>>()
                })
                .transpose()?,
            agent_modes: patch.agent_modes.map(Vec::from).unwrap_or_default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cyrano_domain::value_objects::{AgentMode, Change, ModelRef, Theme};
    use serde_json::{json, Value};

    fn read(wire: Value) -> SettingsPatch {
        let request: SettingsPatchRequest = serde_json::from_value(wire).unwrap();
        SettingsPatch::try_from(request).unwrap()
    }

    #[test]
    fn a_patch_carries_only_what_it_names() {
        let wire = json!({
            "theme": "light",
            "defaultModel": {"type": "set", "value": "anthropic/claude-opus-5-5"},
            "agentModes": {"plan": {"prompt": "Plan {{project}}."}}
        });

        let patch = read(wire);

        assert_eq!(patch.theme, Some(Theme::Light));
        assert_eq!(
            patch.default_model,
            Change::Set(ModelRef::new("anthropic", "claude-opus-5-5"))
        );
        assert_eq!(patch.agent_modes.len(), 1);
        assert_eq!(patch.agent_modes[0].0, AgentMode::Plan);
        assert_eq!(patch.profile_name, Change::Keep);
        assert_eq!(patch.worktree_per_agent, None);
        assert_eq!(patch.hidden_models, None);
    }

    #[test]
    fn a_reset_or_a_blank_default_model_clears_it() {
        for change in [json!({"type": "reset"}), json!({"type": "set", "value": ""})] {
            let patch = read(json!({ "defaultModel": change }));
            assert_eq!(patch.default_model, Change::Reset, "{change}");
        }
    }

    #[test]
    fn a_change_left_out_or_null_keeps_the_stored_value() {
        for wire in [json!({}), json!({"defaultModel": null})] {
            assert_eq!(read(wire.clone()), SettingsPatch::default(), "{wire}");
        }
    }
}
