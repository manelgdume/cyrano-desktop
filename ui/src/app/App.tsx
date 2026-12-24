import { QueryClientProvider } from "@tanstack/react-query";
import { MotionRoot } from "@/lib/motion";
import { Shell } from "@/features/shell/Shell";
import { useBackendEvents } from "./events";
import { queryClient } from "./queries/client";
import { useSettings } from "./queries/settings";
import { useTheme } from "@/hooks/use-theme";
import { setLanguage } from "./i18n";

function ThemedShell() {
  const settings = useSettings();
  useTheme(settings.data?.theme);
  useBackendEvents();
  const language = settings.data?.language ?? "en";
  setLanguage(language);
  // Remount on language change so every t() call re-reads the dictionary.
  return <Shell key={language} />;
}

export function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <MotionRoot>
        <ThemedShell />
      </MotionRoot>
    </QueryClientProvider>
  );
}
