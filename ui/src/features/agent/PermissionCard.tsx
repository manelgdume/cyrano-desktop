import { useMutation } from "@tanstack/react-query";
import { CircleAlert } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useSettings } from "@/app/queries/settings";
import { commands, field, asString, type PermissionDecision, type PermissionRequest } from "@/ipc/api";
import { msg, t } from "@/app/i18n";
import { ErrorMessage } from "@/components/error-message";
import { ICON } from "@/lib/icons";

/** Render through `t()`. */
const WHY: Record<string, string> = {
  bash: msg("The agent wants to run this command:"),
  edit: msg("The agent wants to edit this file:"),
  write: msg("The agent wants to write this file:"),
  mcp: msg("The agent wants to use this plugin tool:"),
};

/** "Permission needed" card: Allow / Always allow / Deny. "Always allow" adds to the allowlist,
 *  so it is only offered while the allowlist is in use. */
export function PermissionCard({ request }: { request: PermissionRequest }) {
  const settings = useSettings();
  const allowlist = settings.data?.permissionMode !== "always_ask";
  const command = asString(field(request.input, "command"));
  const detail = command ? `$ ${command}` : request.summary;

  const decide = useMutation({
    mutationFn: (decision: PermissionDecision) =>
      commands.resolvePermissionCommand({ requestId: request.id, decision }),
  });
  // Once decided, the card goes when the backend says so.
  const busy = decide.isPending || decide.isSuccess;

  return (
    <div
      role="group"
      aria-label={t("Permission needed")}
      className="flex flex-col gap-3 rounded-lg border border-attention-border bg-card px-4 py-3.5"
    >
      <div className="flex items-center gap-2 font-medium text-status-permission">
        <CircleAlert size={ICON.sm} />
        {t("Permission needed")}
      </div>
      <p className="m-0 text-foreground-soft">
        {t(WHY[request.kind] ?? msg("The agent wants to use {tool}:"), { tool: request.tool })}
      </p>
      {request.subagent && (
        <p className="m-0 text-sm text-muted-foreground">
          {t("Asked by the subagent “{title}”.", { title: request.subagent })}
        </p>
      )}
      <code className="block overflow-x-auto rounded-md border border-border-strong bg-muted px-3 py-2.5 font-mono text-xs whitespace-pre-wrap text-foreground">
        {detail}
      </code>
      <div className="flex flex-wrap gap-2">
        <Button disabled={busy} onClick={() => decide.mutate("allow")} className="px-3.5 text-base">
          {t("Allow")}
        </Button>
        {allowlist && (
          <Button
            variant="outline"
            disabled={busy}
            onClick={() => decide.mutate("always_allow")}
            title={
              request.rulePattern
                ? t("Adds to the allowlist, for every project: {tool} {rulePattern}", {
                    tool: request.tool,
                    rulePattern: request.rulePattern,
                  })
                : t("Adds {tool} to the allowlist, for every project", { tool: request.tool })
            }
            className="text-base"
          >
            {t("Always allow")}
          </Button>
        )}
        <Button
          variant="outline"
          disabled={busy}
          onClick={() => decide.mutate("deny")}
          className="text-base text-danger hover:text-danger"
        >
          {t("Deny")}
        </Button>
      </div>
      <ErrorMessage error={decide.error} className="text-xs" />
    </div>
  );
}
