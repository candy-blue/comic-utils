import { useCallback, useEffect, useMemo, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, FolderTree, Package, RotateCcw } from "lucide-react";
import { toast } from "sonner";
import { PageHeader } from "@/components/PageHeader";
import { ActionBar } from "@/components/ActionBar";
import { DropZone } from "@/components/DropZone";
import { FileList } from "@/components/FileList";
import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";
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
import { t, type Lang } from "@/lib/i18n";

interface PackPageProps {
  lang: Lang;
  onGoTasks: () => void;
}

const FORMATS: ArchiveFormat[] = ["cbz", "zip", "pdf", "epub", "7z"];

export function PackPage({ lang, onGoTasks }: PackPageProps) {
  const { settings, update } = useSettingsStore();
  const paths = useQueueStore((s) => s.paths.pack);
  const outputDir = useQueueStore((s) => s.outputDirs.pack);
  const meta = useQueueStore((s) => s.meta);
  const add = useQueueStore((s) => s.add);
  const remove = useQueueStore((s) => s.remove);
  const clear = useQueueStore((s) => s.clear);
  const setOutputDir = useQueueStore((s) => s.setOutputDir);
  const setMeta = useQueueStore((s) => s.setMeta);
  const [submitting, setSubmitting] = useState(false);

  const handleAdd = useCallback((incoming: string[]) => add("pack", incoming), [add]);

  useEffect(() => {
    if (!isTauri() || paths.length === 0) return;
    let active = true;
    api
      .inspectPaths(paths, "folder", settings.packRecursive)
      .then((items) => {
        if (active) setMeta(items);
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, [paths, settings.packRecursive, setMeta]);

  const summary = useMemo(() => {
    if (paths.length === 0) return undefined;
    let archives = 0;
    let images = 0;
    let hasMeta = false;
    for (const p of paths) {
      const m = meta[p];
      if (m) {
        hasMeta = true;
        archives += m.archiveCount;
        images += m.imageCount;
      }
    }
    if (!hasMeta) return undefined;
    return t(lang, "actionBarPackSummary", { n: paths.length, archives, images });
  }, [lang, meta, paths]);

  const chooseOutputDir = async () => {
    if (!isTauri()) return;
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === "string") {
      setOutputDir("pack", selected);
    }
  };

  const handleStart = async () => {
    if (paths.length === 0) {
      toast.warning(t(lang, "toastNoFiles"));
      return;
    }
    setSubmitting(true);
    try {
      const created = await api.enqueuePack({
        paths,
        format: settings.packFormat,
        recursive: settings.packRecursive,
        outputDir,
      });
      toast.success(t(lang, "toastAddedTasks", { n: created.length }));
      clear("pack");
      onGoTasks();
    } catch (err) {
      toast.error(`${t(lang, "toastErrorPrefix")}${String(err)}`);
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="flex flex-1 flex-col gap-5">
      <PageHeader title={t(lang, "packTitle")} subtitle={t(lang, "packSubtitle")} />

      <DropZone
        mode="folder"
        title={t(lang, "dropPackText")}
        hint={t(lang, "dropPackHint")}
        lang={lang}
        onPathsSelected={handleAdd}
      />

      <FileList
        paths={paths}
        mode="folder"
        lang={lang}
        meta={meta}
        onRemove={(p) => remove("pack", p)}
        onClear={() => clear("pack")}
      />

      <SettingGroup title={t(lang, "packGroupOptions")}>
        <SettingCard
          icon={<Package className="h-5 w-5" />}
          title={t(lang, "packFormatTitle")}
          description={t(lang, "packFormatDesc")}
        >
          <Select
            value={settings.packFormat}
            onValueChange={(v) => update({ packFormat: v as ArchiveFormat })}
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
          icon={<FolderTree className="h-5 w-5" />}
          title={t(lang, "packRecursiveTitle")}
          description={t(lang, "packRecursiveDesc")}
        >
          <Switch
            checked={settings.packRecursive}
            onCheckedChange={(v) => update({ packRecursive: v })}
          />
        </SettingCard>

        <SettingCard
          icon={<FolderOpen className="h-5 w-5" />}
          title={t(lang, "packOutputTitle")}
          description={outputDir || t(lang, "packOutputDefault")}
          selectableDescription={Boolean(outputDir)}
        >
          {outputDir && (
            <Button variant="subtle" size="sm" onClick={() => setOutputDir("pack", null)}>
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
        label={t(lang, "btnStartPack")}
        busy={submitting}
        lang={lang}
        onStart={handleStart}
      />
    </div>
  );
}
