use cyrano_domain::entities::CatalogEntry;
use cyrano_domain::value_objects::{BuiltinTool, HookEvent, PluginSpec};

/// The hooks that come with the app, for the shell of each system.
pub(super) struct BuiltinHooks;

impl BuiltinHooks {
    pub(super) fn entries() -> Vec<CatalogEntry> {
        Self::guards()
            .into_iter()
            .chain([Self::format_with_prettier()])
            .chain(Self::sounds())
            .collect()
    }

    fn guards() -> [CatalogEntry; 2] {
        [
            Self::entry(
                "hook-protect-main",
                "Protect main branch",
                "Stops the agent from pushing when the current branch is main or master.",
                PluginSpec::Hook {
                    event: HookEvent::PreToolUse,
                    tools: Self::names(&[BuiltinTool::Bash]),
                    pattern: Some("git push".into()),
                    command: Self::for_this_system(
                        "if ((git branch --show-current) -in 'main', 'master') \
                         { [Console]::Error.WriteLine('pushing to main is blocked'); exit 1 }",
                        "case \"$(git branch --show-current)\" in main|master) \
                         echo 'pushing to main is blocked' >&2; exit 1;; esac",
                    ),
                },
            ),
            Self::entry(
                "hook-protect-env-files",
                "Protect .env files",
                "Stops the agent's file tools from reading or changing .env files. Examples and templates \
                 are left alone.",
                PluginSpec::Hook {
                    event: HookEvent::PreToolUse,
                    tools: Self::names(&[
                        BuiltinTool::ReadFile,
                        BuiltinTool::EditFile,
                        BuiltinTool::WriteFile,
                    ]),
                    pattern: Some(".env".into()),
                    command: Self::for_this_system(
                        "if ($env:CYRANO_TOOL_TARGET -notmatch '\\.(example|sample|template)$') \
                         { [Console]::Error.WriteLine('.env files are off limits'); exit 1 }",
                        "case \"$CYRANO_TOOL_TARGET\" in *.example|*.sample|*.template) ;; \
                         *) echo '.env files are off limits' >&2; exit 1;; esac",
                    ),
                },
            ),
        ]
    }

    fn format_with_prettier() -> CatalogEntry {
        Self::entry(
            "hook-prettier",
            "Format with Prettier",
            "Formats each file the agent changes, in projects that have Prettier installed.",
            PluginSpec::Hook {
                event: HookEvent::PostToolUse,
                tools: Self::names(&[BuiltinTool::EditFile, BuiltinTool::WriteFile]),
                pattern: None,
                command: Self::for_this_system(
                    "npx --no-install prettier --write --ignore-unknown $env:CYRANO_TOOL_TARGET",
                    "npx --no-install prettier --write --ignore-unknown \"$CYRANO_TOOL_TARGET\"",
                ),
            },
        )
    }

    fn sounds() -> [CatalogEntry; 2] {
        let sound = |event: HookEvent, windows: &str, macos: &str| PluginSpec::Hook {
            event,
            tools: vec![],
            pattern: None,
            command: Self::for_this_system(
                &format!(
                    "(New-Object System.Media.SoundPlayer \"$env:WINDIR\\Media\\{windows}.wav\").PlaySync()"
                ),
                &format!("afplay /System/Library/Sounds/{macos}.aiff"),
            ),
        };
        [
            Self::entry(
                "hook-sound-when-done",
                "Sound when it finishes",
                "Plays a sound each time an agent is done with a prompt.",
                sound(HookEvent::RunEnded, "tada", "Glass"),
            ),
            Self::entry(
                "hook-sound-when-asked",
                "Sound when it needs you",
                "Plays a sound each time an agent waits for your approval.",
                sound(HookEvent::PermissionRequested, "notify", "Ping"),
            ),
        ]
    }

    /// Hooks run in PowerShell on Windows and in the user's shell elsewhere.
    fn for_this_system(powershell: &str, posix: &str) -> String {
        if cfg!(windows) { powershell } else { posix }.into()
    }

    fn names(tools: &[BuiltinTool]) -> Vec<String> {
        tools.iter().map(|tool| tool.name().into()).collect()
    }

    fn entry(id: &str, name: &str, description: &str, spec: PluginSpec) -> CatalogEntry {
        CatalogEntry {
            id: id.into(),
            name: name.into(),
            description: description.into(),
            spec,
            category: None,
            homepage: None,
            inputs: vec![],
        }
    }
}

#[cfg(test)]
#[path = "builtin_hooks_tests.rs"]
mod tests;
