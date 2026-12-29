import {
  FolderOpen,
  Pause,
  Play,
  RefreshCw,
  RotateCw,
  Trash2,
  X,
  FolderArchive,
  ImageDown,
  AlertCircle,
} from "lucide-react";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { toast } from "sonner";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/setting-card";
import { api, type TaskItem } from "@/lib/tauri";
import { t, type Lang } from "@/lib/i18n";

interface TaskCardProps {
  task: TaskItem;
  lang: Lang;
}

export function TaskCard({ task, lang }: TaskCardProps) {
  const opMeta = {
    pack: {
      label: t(lang, "taskTabPack"),
      icon: <FolderArchive className="h-4 w-4 text-[var(--accent)]" />,
    },
    convert: {
      label: t(lang, "taskTabConvert"),
      icon: <RefreshCw className="h-4 w-4 text-[var(--accent)]" />,
    },
    extract: {
      label: t(lang, "taskTabExtract"),
      icon: <ImageDown className="h-4 w-4 text-[var(--accent)]" />,
    },
  }[task.operation];

  const statusMeta = {
    pending: { label: t(lang, "taskStatusPending"), variant: "neutral" as const, bar: "accent" as const },
    running: { label: t(lang, "taskStatusRunning"), variant: "accent" as const, bar: "accent" as const },
    paused: { label: t(lang, "taskStatusPaused"), variant: "caution" as const, bar: "caution" as const },
    completed: { label: t(lang, "taskStatusCompleted"), variant: "success" as const, bar: "success" as const },
    skipped: { label: t(lang, "taskStatusSkipped"), variant: "neutral" as const, bar: "accent" as const },
    failed: { label: t(lang, "taskStatusFailed"), variant: "critical" as const, bar: "critical" as const },
    cancelled: { label: t(lang, "taskStatusCancelled"), variant: "neutral" as const, bar: "caution" as const },
  }[task.status];

  const isActive = task.status === "running" || task.status === "pending";
  const isPaused = task.status === "paused";
  const isFinished =
    task.status === "completed" ||
    task.status === "skipped" ||
    task.status === "failed" ||
    task.status === "cancelled";
  const canRetry = task.status === "failed" || task.status === "cancelled";
  const hideProgress = task.status === "completed" || task.status === "skipped";

  const handleReveal = async () => {
    const target = task.output || task.source;
    try {
      await revealItemInDir(target);
    } catch (err) {
      toast.error(`${t(lang, "toastOpenFailed")}${String(err)}`);
    }
  };

  const handleRetry = async () => {
    const ok = await api.retryTask(task.id);
    if (ok) {
      toast.info(t(lang, "toastRetriedOne"));
    }
  };

  const extractedSummary =
    task.operation === "extract" && task.status === "completed" && task.message
      ? t(lang, "taskExtractedCount", { n: task.message })
      : null;

  return (
    <div className="card flex flex-col gap-2.5 px-4 py-3">
      <div className="flex items-center justify-between gap-3">
        <div className="flex min-w-0 items-center gap-3">
          <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-md bg-[var(--accent-soft)]">
            {opMeta.icon}
          </div>
          <div className="min-w-0">
            <div className="truncate text-sm font-medium text-[var(--text-primary)]">
              {task.name}
            </div>
            <div
              className="mt-0.5 flex min-w-0 items-center gap-1.5 text-xs text-[var(--text-tertiary)]"
              title={task.output || task.source}
            >
              <span className="shrink-0">
                {opMeta.label}
                {task.targetFormat ? ` · → ${task.targetFormat.toUpperCase()}` : ""}
              </span>
              <span className="shrink-0">·</span>
              <span className="selectable truncate">
                {extractedSummary ? `${extractedSummary} · ` : ""}
                {task.output || task.source}
              </span>
            </div>
          </div>
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          <Badge variant={statusMeta.variant}>{statusMeta.label}</Badge>
          {!hideProgress && (
            <span className="w-9 text-right text-xs tabular-nums text-[var(--text-secondary)]">
              {task.progress}%
            </span>
          )}

          {isActive && (
            <Button
              variant="subtle"
              size="icon"
              className="h-7 w-7"
              title={t(lang, "taskActionPause")}
              onClick={() => api.pauseTask(task.id)}
            >
              <Pause className="h-3.5 w-3.5" />
            </Button>
          )}
          {isPaused && (
            <Button
              variant="subtle"
              size="icon"
              className="h-7 w-7"
              title={t(lang, "taskActionResume")}
              onClick={() => api.resumeTask(task.id)}
            >
              <Play className="h-3.5 w-3.5" />
            </Button>
          )}
          {canRetry && (
            <Button
              variant="subtle"
              size="icon"
              className="h-7 w-7"
              title={t(lang, "taskActionRetry")}
              onClick={handleRetry}
            >
              <RotateCw className="h-3.5 w-3.5" />
            </Button>
          )}
          {!isFinished && (
            <Button
              variant="subtle"
              size="icon"
              className="h-7 w-7"
              title={t(lang, "taskActionCancel")}
              onClick={() => api.cancelTask(task.id)}
            >
              <X className="h-3.5 w-3.5" />
            </Button>
          )}
          {(task.status === "completed" || task.status === "skipped") && (
            <Button
              variant="subtle"
              size="icon"
              className="h-7 w-7"
              title={t(lang, "taskActionOpen")}
              onClick={handleReveal}
            >
              <FolderOpen className="h-3.5 w-3.5" />
            </Button>
          )}
          {isFinished && (
            <Button
              variant="subtle"
              size="icon"
              className="h-7 w-7 text-[var(--text-tertiary)] hover:text-[var(--critical)]"
              title={t(lang, "taskActionDelete")}
              onClick={() => api.deleteTask(task.id)}
            >
              <Trash2 className="h-3.5 w-3.5" />
            </Button>
          )}
        </div>
      </div>

      {!hideProgress && (
        <Progress value={task.progress} variant={statusMeta.bar} />
      )}

      {task.error && (
        <div className="selectable flex items-start gap-2 rounded-[6px] bg-[var(--critical-soft)] px-3 py-2 text-xs text-[var(--critical)]">
          <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0" />
          <span className="break-all">{task.error}</span>
        </div>
      )}
    </div>
  );
}
