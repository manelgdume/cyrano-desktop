// Typed access to the backend. `bindings.ts` is generated from Rust (see
// crates/infrastructure/ipc/specta_builder.rs); this module only re-exports friendlier names.
import { commands, events } from "./bindings";
import type {
  AgentActivityResponse,
  AgentRunEndResponse_Serialize,
  AgentRunResponse_Serialize,
  AttachmentResponse,
  BlockResponse_Serialize,
  CatalogEntryResponse_Serialize,
  CatalogInputResponse,
  ChangeRequest,
  BranchResponse,
  CommitResponse,
  CustomEndpointResponse,
  DiffLineResponse_Serialize,
  EffortResponse,
  FileChangeResponse,
  FileDiffResponse_Serialize,
  FilePatchResponse_Serialize,
  FoundSkillResponse,
  GetFileViewCommandResponse_Serialize,
  GetSessionHistoryCommandResponse_Serialize,
  GetUsageCommandResponse_Serialize,
  GitRecordResponse,
  HookEventResponse,
  HunkResponse_Serialize,
  IpcError,
  LocalServerResponse,
  McpTransportResponse,
  MessageResponse_Serialize,
  ListRewindFilesCommandResponse,
  ModelInputsResponse,
  ModelResponse,
  PermissionDecisionRequest,
  PermissionModeResponse,
  PermissionRequestResponse_Serialize,
  PermissionRuleResponse_Serialize,
  PluginCategoryResponse,
  PluginResponse_Serialize,
  PluginSpecResponse_Serialize,
  ProjectResponse,
  ProviderResponse_Serialize,
  ProviderUsageResponse,
  PullRequestResponse,
  RepoOperationResponse,
  RepoStatusResponse_Serialize,
  RepoWorktreeResponse_Serialize,
  ServerProbeResponse_Serialize,
  SessionOverviewResponse_Serialize,
  SessionResponse_Serialize,
  SessionStatusResponse,
  SessionUsageResponse_Serialize,
  SettingsResponse_Serialize,
  SkillUseResponse,
  StageActionRequest,
  StashActionRequest_Deserialize,
  StashResponse,
  StashScopeRequest,
  SuggestedSkillResponse,
  SyncActionRequest,
  TerminalResponse_Serialize,
  ThemeResponse,
  ToolCallResponse_Serialize,
  ToolSpecResponse,
  SettingsPatchRequest_Deserialize,
  PromptVariableResponse,
  AgentModeResponse,
  ToolCallStatusResponse,
  UpdateSessionCommandRequest_Deserialize,
  UsagePeriodRequest,
  UsageTotalResponse,
  Value,
} from "./bindings";

export { commands, events };
export type Attachment = AttachmentResponse;
export type RewindFiles = ListRewindFilesCommandResponse;
/** The files a model takes as they are. */
export type ModelInputs = ModelInputsResponse;
export type Project = ProjectResponse;
/** A session as it is stored, without what its runs say. */
export type StoredSession = SessionResponse_Serialize;
export type SessionOverview = SessionOverviewResponse_Serialize;
/** What an agent did, or is doing, with one prompt. */
export type AgentRun = AgentRunResponse_Serialize;
/** What an agent does while it writes nothing. */
export type AgentActivity = AgentActivityResponse;
export type AgentRunEnd = AgentRunEndResponse_Serialize;
/** A session and how its last run is: `new` when it has none, and no `end` while it works. */
export type Session = StoredSession & Pick<AgentRun, "status" | "end" | "contextTokens">;
export type Terminal = TerminalResponse_Serialize;
export type SessionStatus = SessionStatusResponse;
export type Settings = SettingsResponse_Serialize;
/** What an update does to a value that has a default; leaving the field out keeps the value.
 *  Made with `changeTo` in `ipc/change.ts`. */
export type Change<T> = ChangeRequest<T>;
/** Only what changes in a session. */
export type SessionChanges = Omit<UpdateSessionCommandRequest_Deserialize, "sessionId">;
/** Only the settings that change. */
export type SettingsPatch = SettingsPatchRequest_Deserialize;
export type PermissionMode = PermissionModeResponse;
export type AgentMode = AgentModeResponse;
export type ToolSpec = ToolSpecResponse;
export type PromptVariable = PromptVariableResponse;
export type PermissionDecision = PermissionDecisionRequest;
export type Theme = ThemeResponse;
export type Effort = EffortResponse;
export type Block = BlockResponse_Serialize;
export type Message = MessageResponse_Serialize;
export type ToolCall = ToolCallResponse_Serialize;
export type ToolCallStatus = ToolCallStatusResponse;
export type PermissionRequest = PermissionRequestResponse_Serialize;
export type SessionHistory = GetSessionHistoryCommandResponse_Serialize;
export type Provider = ProviderResponse_Serialize;
export type Model = ModelResponse;
export type ServerProbe = ServerProbeResponse_Serialize;
export type LocalServer = LocalServerResponse;
export type CustomEndpoint = CustomEndpointResponse;
export type PermissionRule = PermissionRuleResponse_Serialize;
/** What was spent on models in a period. */
export type Usage = GetUsageCommandResponse_Serialize;
export type UsagePeriod = UsagePeriodRequest;
export type UsageTotal = UsageTotalResponse;
export type ProviderUsage = ProviderUsageResponse;
export type SessionUsage = SessionUsageResponse_Serialize;
export type RepoStatus = RepoStatusResponse_Serialize;
export type FileChange = FileChangeResponse;
export type FileDiff = FileDiffResponse_Serialize;
export type Hunk = HunkResponse_Serialize;
export type DiffLine = DiffLineResponse_Serialize;
export type FileView = GetFileViewCommandResponse_Serialize;
export type StageAction = StageActionRequest;
export type StashAction = StashActionRequest_Deserialize;
export type Stash = StashResponse;
export type SyncAction = SyncActionRequest;
export type StashScope = StashScopeRequest;
export type Branch = BranchResponse;
export type RepoOperation = RepoOperationResponse;
export type Worktree = RepoWorktreeResponse_Serialize;
export type FilePatch = FilePatchResponse_Serialize;
export type GitRecord = GitRecordResponse;
export type Commit = CommitResponse;
export type PullRequest = PullRequestResponse;
export type Plugin = PluginResponse_Serialize;
export type PluginSpec = PluginSpecResponse_Serialize;
export type McpTransport = McpTransportResponse;
export type HookEvent = HookEventResponse;
/** A skill of a public repository that the app suggests. */
export type SuggestedSkill = SuggestedSkillResponse;
/** A skill of a repository or a folder, to choose whether to install it. */
export type FoundSkill = FoundSkillResponse;
export type SkillUse = SkillUseResponse;
export type PluginCategory = PluginCategoryResponse;
export type CatalogEntry = CatalogEntryResponse_Serialize;
export type CatalogInput = CatalogInputResponse;
export type Json = Value;
export type { IpcError };

type Events = typeof events;
/** One typed Tauri event per domain event: the `xxxx_event_response` types in `crates/infrastructure/response`. */
export type BackendEventName = keyof Events;
export type BackendEventPayload<K extends BackendEventName> = Parameters<
  Parameters<Events[K]["listen"]>[0]
>[0]["payload"];
export type BackendEvent = {
  [K in BackendEventName]: { name: K; payload: BackendEventPayload<K> };
}[BackendEventName];

export function isIpcError(failure: unknown): failure is IpcError {
  return typeof failure === "object" && failure !== null && "kind" in failure && "message" in failure;
}

export function errorMessage(failure: unknown): string {
  if (isIpcError(failure)) return failure.message;
  if (failure instanceof Error) return failure.message;
  return String(failure);
}

/** Reads `obj[key]` from a JSON value when it is an object. */
export function field(json: Value | undefined, key: string): Value | undefined {
  return json && typeof json === "object" && !Array.isArray(json) ? json[key] : undefined;
}

export function asString(json: Value | undefined): string | undefined {
  return typeof json === "string" ? json : undefined;
}

export function asNumber(json: Value | undefined): number | undefined {
  return typeof json === "number" ? json : undefined;
}
