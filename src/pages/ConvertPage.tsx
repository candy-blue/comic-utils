import { useCallback, useEffect, useMemo, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, RefreshCw, RotateCcw } from "lucide-react";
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
import { api, isTauri, type ArchiveFormat } from "@/lib/tauri";
import { useSettingsStore } from "@/store/settingsStore";
import { useQueueStore } from "@/store/queueStore";
import { formatBytes } from "@/lib/utils";
import { t, type Lang } from "@/lib/i18n";

interface ConvertPageProps {
  lang: Lang;
  onGoTasks: () => void;
}

const FORMATS: ArchiveFormat[] = ["cbz", "zip", "pdf", "epub", "7z"];

export function ConvertPage({ lang, onGoTasks }: ConvertPageProps) {
  const { settings, update } = useSettingsStore();
  const paths = useQueueStore((s) => s.paths.convert);
  const outputDir = useQueueStore((s) => s.outputDirs.convert);
  const meta = useQueueStore((s) => s.meta);
  const add = useQueueStore((s) => s.add);
  const remove = useQueueStore((s) => s.remove);
  const clear = useQueueStore((s) => s.clear);
  const setOutputDir = useQueueStore((s) => s.setOutputDir);
  const setMeta = useQueueStore((s) => s.setMeta);
  const [submitting, setSubmitting] = useState(false);

  const handleAdd = useCallback((incoming: string[]) => add("convert", incoming), [add]);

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
      setOutputDir("convert", selected);
    }
  };

  const handleStart = async () => {
    if (paths.length === 0) {
      toast.warning(t(lang, "toastNoFiles"));
      return;
    }
    setSubmitting(true);
    try {
      const created = await api.enqueueConvert({
        paths,
        format: settings.convertFormat,
        outputDir,
      });
      toast.success(t(lang, "toastAddedTasks", { n: created.length }));
      clear("convert");
      onGoTasks();
    } catch (err) {
      toast.error(`${t(lang, "toastErrorPrefix")}${String(err)}`);
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="flex flex-1 flex-col gap-5">
      <PageHeader title={t(lang, "convertTitle")} subtitle={t(lang, "convertSubtitle")} />

      <DropZone
        mode="file"
        title={t(lang, "dropConvertText")}
        hint={t(lang, "dropConvertHint")}
        lang={lang}
        onPathsSelected={handleAdd}
      />

      <FileList
        paths={paths}
        mode="file"
        lang={lang}
        meta={meta}
        onRemove={(p) => remove("convert", p)}
        onClear={() => clear("convert")}
      />

      <SettingGroup title={t(lang, "convertGroupOptions")}>
        <SettingCard
          icon={<RefreshCw className="h-5 w-5" />}
          title={t(lang, "convertFormatTitle")}
          description={t(lang, "convertFormatDesc")}
        >
          <Select
            value={settings.convertFormat}
            onValueChange={(v) => update({ convertFormat: v as ArchiveFormat })}
          >
            <SelectTrigger>
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {FORMATS.map((fmt) => (
                <SelectItem key={fmt} value={fmt}>
                  {fmt.toUpperCase()}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </SettingCard>

        <SettingCard
          icon={<FolderOpen className="h-5 w-5" />}
          title={t(lang, "convertOutputTitle")}
          description={outputDir || t(lang, "convertOutputDefault")}
          selectableDescription={Boolean(outputDir)}
        >
          {outputDir && (
            <Button variant="subtle" size="sm" onClick={() => setOutputDir("convert", null)}>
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
        label={t(lang, "btnStartConvert")}
        busy={submitting}
        lang={lang}
        onStart={handleStart}
      />
    </div>
  );
}
