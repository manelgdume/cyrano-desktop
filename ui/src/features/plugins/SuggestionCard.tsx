import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink } from "lucide-react";
import type { ReactNode } from "react";
import { t } from "@/app/i18n";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { ICON } from "@/lib/icons";
import { PluginLogo } from "./PluginLogo";

/** Something to install: what it is, whose, and in `action` the button that installs it. */
export function SuggestionCard({
  name,
  description,
  source,
  publisher,
  badge,
  homepage,
  action,
  children,
}: {
  name: string;
  description: string;
  /** Where its plugin will come from, for its logo. */
  source: string | null;
  publisher?: string;
  badge?: string;
  homepage: string | null;
  /** None while `children` ask for something else. */
  action?: ReactNode;
  children?: ReactNode;
}) {
  return (
    <Card className="gap-2.5 bg-panel p-4">
      <div className="flex items-center gap-2.5">
        <PluginLogo name={name} source={source} />
        <div className="min-w-0 flex-1">
          <div className="truncate font-medium" title={name}>
            {name}
          </div>
          {publisher && (
            <div className="truncate font-mono text-2xs text-muted-foreground" title={publisher}>
              {publisher}
            </div>
          )}
        </div>
        {badge && <Badge>{badge}</Badge>}
      </div>
      <p className="m-0 line-clamp-3 flex-1 text-sm text-foreground-subtle">{description}</p>
      {children}
      {action && (
        <div className="flex items-center gap-2">
          {homepage && (
            <Button variant="link" size="xs" onClick={() => void openUrl(homepage)} className="gap-1">
              {t("Homepage")} <ExternalLink size={ICON.xs} />
            </Button>
          )}
          <span className="flex-1" />
          {action}
        </div>
      )}
    </Card>
  );
}
