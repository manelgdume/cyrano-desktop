import type { Settings } from "@/ipc/api";
import { SectionTitle } from "../controls";
import { ModelList } from "./ModelList";
import { Providers } from "./Providers";
import { t } from "@/app/i18n";

/** Where models come from (API keys, local servers, endpoints) and every model there is. */
export function ModelsSection({ settings }: { settings: Settings }) {
  return (
    <>
      <SectionTitle
        title={t("Models")}
        description={t(
          "Where your models come from, and every model you can pick. Keys are stored in your system keychain and only sent to their provider.",
        )}
      />
      <Providers settings={settings} />
      <ModelList settings={settings} />
    </>
  );
}
