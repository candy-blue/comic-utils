import { useCallback, useEffect, useMemo, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, FolderTree, RotateCcw } from "lucide-react";
import { toast } from "sonner";
import { PageHeader } from "@/components/PageHeader";
import { ActionBar } from "@/components/ActionBar";
import { DropZone } from "@/components/DropZone";
import { FileList } from "@/components/FileList";
import { Button } from "@/components/ui/button";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { SettingCard, SettingGroup } from "@/components/ui/setting-card";
import { api, isTauri, type ExtractMode } from "@/lib/tauri";
import { useSettingsStore } from "@/store/settingsStore";
import { useQueueStore } from "@/store/queueStore";
import { formatBytes } from "@/lib/utils";
import { t, type Lang } from "@/lib/i18n";

interface ExtractPageProps {
  lang: Lang;
  onGoTasks: () => void;
}

export function ExtractPage({ lang, onGoTasks }: ExtractPageProps) {
  const { settings, update } = useSettingsStore();
  const paths = useQueueStore((s) => s.paths.extract);
  const outputDir = useQueueStore((s) => s.outputDirs.extract);
  const meta = useQueueStore((s) => s.meta);
  const add = useQueueStore((s) => s.add);
  const remove = useQueueStore((s) => s.remove);
  const clear = useQueueStore((s) => s.clear);
  const setOutputDir = useQueueStore((s) => s.setOutputDir);
  const setMeta = useQueueStore((s) => s.setMeta);
  const [submitting, setSubmitting] = useState(false);

  const handleAdd = useCallback((incoming: string[]) => add("extract", incoming), [add]);

  useEffect(() => {
    if (!isTauri() || paths.length === 0) return;
    let active = true;
    api
      .inspectPaths(paths, "file", false)
      .then((items) => {
        if (active) setMeta(items);
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, [paths, setMeta]);

  const summary = useMemo(() => {
    if (paths.length === 0) return undefined;
    let totalSize = 0;
    let hasMeta = false;
    for (const p of paths) {
      const m = meta[p];
      if (m) {
        hasMeta = true;
        totalSize += m.sizeBytes;
      }
    }
    if (!hasMeta) return undefined;
    return t(lang, "actionBarFileSummary", { n: paths.length, size: formatBytes(totalSize) });
  }, [lang, meta, paths]);

  const chooseOutputDir = async () => {
    if (!isTauri()) return;
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === "string") {
      setOutputDir("extract", selected);
    }
  };

  const handleStart = async () => {
    if (paths.length === 0) {
      toast.warning(t(lang, "toastNoFiles"));
      return;
    }
    setSubmitting(true);
    try {
      const created = await api.enqueueExtract({
        paths,
        outputDir,
        mode: settings.extractMode,
      });
      toast.success(t(lang, "toastAddedTasks", { n: created.length }));
      clear("extract");
      onGoTasks();
    } catch (err) {
      toast.error(`${t(lang, "toastErrorPrefix")}${String(err)}`);
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="flex flex-1 flex-col gap-5">
      <PageHeader title={t(lang, "extractTitle")} subtitle={t(lang, "extractSubtitle")} />

      <DropZone
        mode="file"
        title={t(lang, "dropExtractText")}
        hint={t(lang, "dropExtractHint")}
        lang={lang}
        onPathsSelected={handleAdd}
      />

      <FileList
        paths={paths}
        mode="file"
        lang={lang}
        meta={meta}
        onRemove={(p) => remove("extract", p)}
        onClear={() => clear("extract")}
      />

      <SettingGroup title={t(lang, "extractGroupOptions")}>
        <SettingCard
          icon={<FolderTree className="h-5 w-5" />}
          title={t(lang, "extractModeTitle")}
          description={t(lang, "extractModeDesc")}
        >
          <Select
            value={settings.extractMode}
            onValueChange={(v) => update({ extractMode: v as ExtractMode })}
          >
            <SelectTrigger className="min-w-[190px]">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="preserve">{t(lang, "extractModePreserve")}</SelectItem>
              <SelectItem value="flat">{t(lang, "extractModeFlat")}</SelectItem>
              <SelectItem value="sequential">{t(lang, "extractModeSequential")}</SelectItem>
            </SelectContent>
          </Select>
        </SettingCard>

        <SettingCard
          icon={<FolderOpen className="h-5 w-5" />}
          title={t(lang, "extractOutputTitle")}
          description={outputDir || t(lang, "extractOutputDefault")}
          selectableDescription={Boolean(outputDir)}
        >
          {outputDir && (
            <Button variant="subtle" size="sm" onClick={() => setOutputDir("extract", null)}>
              <RotateCcw className="h-3.5 w-3.5" />
              {t(lang, "btnResetDefault")}
            </Button>
          )}
          <Button variant="standard" size="sm" onClick={chooseOutputDir}>
            {t(lang, "btnChooseDir")}
          </Button>
        </SettingCard>
      </SettingGroup>

      <ActionBar
        count={paths.length}
        summary={summary}
        label={t(lang, "btnStartExtract")}
        busy={submitting}
        lang={lang}
        onStart={handleStart}
      />
    </div>
  );
}
