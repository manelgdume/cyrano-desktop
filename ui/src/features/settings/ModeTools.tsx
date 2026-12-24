import { ChevronRight } from "lucide-react";
import { useState } from "react";
import { msg, t } from "@/app/i18n";
import { Badge } from "@/components/ui/badge";
import { Item, ItemGroup, ItemGroupLabel } from "@/components/ui/item";
import { field, type ToolSpec } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { Collapse } from "@/lib/motion";
import { cn } from "@/lib/utils";

/** `mcp__<plugin>__<tool>` names the plugin a tool comes from. */
function pluginOf(tool: ToolSpec): string | null {
  if (tool.kind !== "mcp") return null;
  const label = /^\[([^\]]+)\]/.exec(tool.description)?.[1];
  return label ?? tool.name.split("__")[1] ?? "Plugin";
}

/** Without the `[Plugin]` prefix the model sees on plugin tools. */
function describe(tool: ToolSpec): string {
  return tool.kind === "mcp" ? tool.description.replace(/^\[[^\]]+\]\s*/, "") : tool.description;
}

/** The name under its plugin's heading: `list_issues` for `mcp__github__list_issues`. */
function shortName(tool: ToolSpec): string {
  return tool.kind === "mcp" ? tool.name.split("__").slice(2).join("__") || tool.name : tool.name;
}

/** Group of the tools Cyrano has itself. */
const BUILT_IN = msg("Built-in");

/** The tools the mode has: built-in ones, then each MCP plugin's. */
export function ModeTools({ tools }: { tools: ToolSpec[] }) {
  const groups = new Map<string, ToolSpec[]>([[BUILT_IN, []]]);
  for (const tool of tools) {
    const name = pluginOf(tool) ?? BUILT_IN;
    groups.set(name, [...(groups.get(name) ?? []), tool]);
  }
  return (
    <div className="flex flex-col gap-1.5">
      <span className="text-xs font-medium text-muted-foreground">
        {t("Tools")} <span className="font-normal">{tools.length}</span>
      </span>
      <ItemGroup aria-label={t("Tools")}>
        {[...groups].flatMap(([name, list]) => [
          <ItemGroupLabel key={`group:${name}`}>
            {name === BUILT_IN ? t(BUILT_IN) : name}
            {name !== BUILT_IN && <Badge>MCP</Badge>}
            <span className="font-normal">{list.length}</span>
          </ItemGroupLabel>,
          ...list.map((tool) => <ToolRow key={tool.name} tool={tool} />),
        ])}
        {groups.size === 1 && (
          <Item className="px-4 py-2 text-xs text-muted-foreground">
            {t("No MCP plugin is enabled. Their tools show here, in every mode, once you add one.")}
          </Item>
        )}
      </ItemGroup>
    </div>
  );
}

/** One line per tool; unfolded, the parameters it takes. */
function ToolRow({ tool }: { tool: ToolSpec }) {
  const [open, setOpen] = useState(false);
  const props = field(tool.inputSchema, "properties");
  const params = props && typeof props === "object" && !Array.isArray(props) ? Object.entries(props) : [];
  const listed = field(tool.inputSchema, "required");
  const required = new Set(Array.isArray(listed) ? listed.filter((name) => typeof name === "string") : []);
  return (
    <Item className="flex-col items-stretch gap-0 p-0">
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
        title={describe(tool)}
        className="flex items-center gap-2.5 px-4 py-1.5 text-left hover:bg-hover"
      >
        <ChevronRight
          size={ICON.xs}
          className={cn("shrink-0 text-foreground-faint transition-transform", open && "rotate-90")}
        />
        <span className="w-44 shrink-0 truncate font-mono text-xs text-foreground">{shortName(tool)}</span>
        <span className="min-w-0 flex-1 truncate text-xs text-muted-foreground">{describe(tool)}</span>
      </button>
      <Collapse open={open}>
        <div className="flex flex-col gap-1 px-4 pt-0.5 pb-2 pl-10">
          <span className="text-xs text-foreground-dim">
            {describe(tool)} <span className="font-mono text-foreground-faint">{tool.name}</span>
          </span>
          {params.length === 0 && (
            <span className="text-xs text-muted-foreground">{t("No parameters.")}</span>
          )}
          {params.map(([name, schema]) => (
            <div key={name} className="flex gap-2 text-xs">
              <span className="shrink-0 font-mono text-foreground-dim">
                {name}
                {required.has(name) ? "" : "?"}
              </span>
              <span className="shrink-0 font-mono text-foreground-faint">
                {String(field(schema, "type") ?? "")}
              </span>
              <span className="min-w-0 text-muted-foreground">
                {String(field(schema, "description") ?? "")}
              </span>
            </div>
          ))}
        </div>
      </Collapse>
    </Item>
  );
}
