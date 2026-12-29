import { useMemo, useState } from "react";
import { Pause, Play, RotateCw, Trash2, XCircle, Inbox } from "lucide-react";
import { toast } from "sonner";
import { PageHeader } from "@/components/PageHeader";
import { Button } from "@/components/ui/button";
import { TaskCard } from "@/components/TaskCard";
import { api, type TaskOperation } from "@/lib/tauri";
import { useTaskStore } from "@/store/taskStore";
import { cn } from "@/lib/utils";
import { t, type Lang } from "@/lib/i18n";

interface TaskPageProps {
  lang: Lang;
}

type FilterKey = "all" | TaskOperation;

export function TaskPage({ lang }: TaskPageProps) {
  const tasks = useTaskStore((s) => s.tasks);
  const [filter, setFilter] = useState<FilterKey>("all");

  const counts = useMemo(() => {
    return {
      all: tasks.length,
      pack: tasks.filter((item) => item.operation === "pack").length,
      convert: tasks.filter((item) => item.operation === "convert").length,
      extract: tasks.filter((item) => item.operation === "extract").length,
    };
  }, [tasks]);

  const filtered = useMemo(() => {
    if (filter === "all") return tasks;
    return tasks.filter((item) => item.operation === filter);
  }, [filter, tasks]);

  const hasPaused = tasks.some((item) => item.status === "paused");
  const hasActive = tasks.some(
    (item) => item.status === "running" || item.status === "pending",
  );
  const hasFailed = tasks.some((item) => item.status === "failed");
  const hasFinished = tasks.some(
    (item) =>
      item.status === "completed" ||
      item.status === "skipped" ||
      item.status === "failed" ||
      item.status === "cancelled",
  );

  const tabs: Array<{ key: FilterKey; label: string }> = [
    { key: "all", label: t(lang, "taskTabAll") },
    { key: "pack", label: t(lang, "taskTabPack") },
    { key: "convert", label: t(lang, "taskTabConvert") },
    { key: "extract", label: t(lang, "taskTabExtract") },
  ];

  const handleTogglePauseAll = async () => {
    if (hasActive) {
      await api.pauseAll();
      toast.info(t(lang, "toastPausedAll"));
    } else if (hasPaused) {
      await api.resumeAll();
      toast.success(t(lang, "toastResumedAll"));
    }
  };

  const handleRetryFailed = async () => {
    const count = await api.retryFailedTasks();
    if (count > 0) {
      toast.info(t(lang, "toastRetriedTasks", { n: count }));
    }
  };

  const handleClearFinished = async () => {
    const count = await api.clearFinishedTasks();
    if (count > 0) {
      toast.success(t(lang, "toastClearedFinished", { n: count }));
    } else {
      toast.info(t(lang, "toastNoFinished"));
    }
  };

  const handleClearAll = async () => {
    await api.clearAllTasks();
    toast.success(t(lang, "toastClearedAll"));
  };

  return (
    <div className="flex flex-1 flex-col">
      <PageHeader
        title={t(lang, "taskTitle")}
        subtitle={t(lang, "taskSubtitle")}
        actions={
          <>
            <Button
              variant="standard"
              size="sm"
              disabled={!hasActive && !hasPaused}
              onClick={handleTogglePauseAll}
            >
              {hasActive ? (
                <>
                  <Pause className="h-3.5 w-3.5" />
                  {t(lang, "btnPauseAll")}
                </>
              ) : (
                <>
                  <Play className="h-3.5 w-3.5" />
                  {t(lang, "btnResumeAll")}
                </>
              )}
            </Button>
            <Button
              variant="standard"
              size="sm"
              disabled={!hasFailed}
              onClick={handleRetryFailed}
            >
              <RotateCw className="h-3.5 w-3.5" />
              {t(lang, "btnRetryFailed")}
            </Button>
            <Button
              variant="standard"
              size="sm"
              disabled={!hasFinished}
              onClick={handleClearFinished}
            >
              <Trash2 className="h-3.5 w-3.5" />
              {t(lang, "btnClearFinished")}
            </Button>
            <Button
              variant="standard"
              size="sm"
              disabled={tasks.length === 0}
              onClick={handleClearAll}
            >
              <XCircle className="h-3.5 w-3.5" />
              {t(lang, "btnClearAll")}
            </Button>
          </>
        }
      />

      {/* Segmented filter tabs */}
      <div className="control mb-4 inline-flex w-fit items-center gap-0.5 rounded-[6px] p-0.5">
        {tabs.map((tab) => {
          const active = filter === tab.key;
          return (
            <button
              key={tab.key}
              type="button"
              onClick={() => setFilter(tab.key)}
              className={cn(
                "flex h-7 cursor-pointer items-center gap-1.5 rounded-[4px] px-3 text-xs font-medium transition-colors",
                active
                  ? "border border-[var(--card-stroke)] bg-[var(--card-bg)] text-[var(--text-primary)] shadow-xs"
                  : "border border-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)]",
              )}
            >
              <span>{tab.label}</span>
              <span
                className={cn(
                  "rounded-full px-1.5 py-0.5 text-[10px] leading-none tabular-nums",
                  active
                    ? "bg-[var(--accent-soft)] text-[var(--accent)]"
                    : "bg-[var(--subtle-selected)] text-[var(--text-tertiary)]",
                )}
              >
                {counts[tab.key]}
              </span>
            </button>
          );
        })}
      </div>

      {filtered.length === 0 ? (
        <div className="card flex flex-1 flex-col items-center justify-center gap-2.5 px-6 py-16 text-center">
          <div className="flex h-12 w-12 items-center justify-center rounded-[10px] bg-[var(--subtle-selected)] text-[var(--text-tertiary)]">
            <Inbox className="h-6 w-6" />
          </div>
          <p className="text-sm font-medium text-[var(--text-primary)]">
            {tasks.length === 0 ? t(lang, "taskEmptyAll") : t(lang, "taskEmptyCategory")}
          </p>
          {tasks.length === 0 && (
            <p className="max-w-md text-xs text-[var(--text-secondary)]">
              {t(lang, "taskEmptyAllDesc")}
            </p>
          )}
        </div>
      ) : (
        <div className="flex flex-col gap-2">
          {filtered.map((task) => (
            <TaskCard key={task.id} task={task} lang={lang} />
          ))}
        </div>
      )}
    </div>
  );
}
