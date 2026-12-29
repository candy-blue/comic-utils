import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type ArchiveFormat = "cbz" | "zip" | "pdf" | "epub" | "7z";
export type ConflictPolicy = "rename" | "skip" | "overwrite";
export type ExtractMode = "preserve" | "flat" | "sequential";
export type WindowMaterial = "solid" | "mica";
export type TaskOperation = "pack" | "convert" | "extract";
export type TaskStatus =
  | "pending"
  | "running"
  | "paused"
  | "completed"
  | "skipped"
  | "failed"
  | "cancelled";

export interface TaskItem {
  id: string;
  operation: TaskOperation;
  source: string;
  output: string | null;
  targetFormat: string | null;
  extractMode?: ExtractMode | null;
  name: string;
  status: TaskStatus;
  progress: number;
  current: number;
  total: number;
  message: string | null;
  error: string | null;
  createdAt: number;
}

export interface PathMeta {
  path: string;
  sizeBytes: number;
  imageCount: number;
  archiveCount: number;
}

export interface AppSettings {
  language: "zh" | "en";
  theme: "system" | "light" | "dark";
  windowMaterial: WindowMaterial;
  packFormat: ArchiveFormat;
  packRecursive: boolean;
  convertFormat: ArchiveFormat;
  concurrentTasks: number;
  conflictPolicy: ConflictPolicy;
  extractMode: ExtractMode;
  notifyOnComplete: boolean;
  autoCheckUpdate: boolean;
}

export interface UpdateInfo {
  hasUpdate: boolean;
  currentVersion: string;
  latestVersion: string;
  releaseUrl: string;
  downloadUrl: string | null;
  releaseNotes: string;
}

export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export const api = {
  getWindowEffect: () => invoke<string>("get_window_effect"),
  restartApp: () => invoke<void>("restart_app"),
  filterPaths: (paths: string[], mode: "folder" | "file") =>
    invoke<string[]>("filter_paths", { paths, mode }),
  inspectPaths: (paths: string[], mode: "folder" | "file", recursive: boolean) =>
    invoke<PathMeta[]>("inspect_paths", { paths, mode, recursive }),

  enqueuePack: (params: {
    paths: string[];
    format: ArchiveFormat;
    recursive: boolean;
    outputDir?: string | null;
  }) => invoke<TaskItem[]>("enqueue_pack", params),

  enqueueConvert: (params: {
    paths: string[];
    format: ArchiveFormat;
    outputDir?: string | null;
  }) => invoke<TaskItem[]>("enqueue_convert", params),

  enqueueExtract: (params: {
    paths: string[];
    outputDir?: string | null;
    mode?: ExtractMode;
  }) => invoke<TaskItem[]>("enqueue_extract", params),

  listTasks: () => invoke<TaskItem[]>("list_tasks"),
  pauseTask: (id: string) => invoke<void>("pause_task", { id }),
  resumeTask: (id: string) => invoke<void>("resume_task", { id }),
  retryTask: (id: string) => invoke<boolean>("retry_task", { id }),
  retryFailedTasks: () => invoke<number>("retry_failed_tasks"),
  cancelTask: (id: string) => invoke<void>("cancel_task", { id }),
  deleteTask: (id: string) => invoke<void>("delete_task", { id }),
  pauseAll: () => invoke<void>("pause_all"),
  resumeAll: () => invoke<void>("resume_all"),
  clearFinishedTasks: () => invoke<number>("clear_finished_tasks"),
  clearAllTasks: () => invoke<void>("clear_all_tasks"),

  getSettings: () => invoke<AppSettings>("get_settings"),
  updateSettings: (settings: AppSettings) =>
    invoke<AppSettings>("update_settings", { settings }),

  checkForUpdates: () => invoke<UpdateInfo>("check_for_updates"),
};

export const events = {
  onTaskAdded: (cb: (task: TaskItem) => void): Promise<UnlistenFn> =>
    listen<TaskItem>("task:added", (e) => cb(e.payload)),
  onTaskUpdated: (cb: (task: TaskItem) => void): Promise<UnlistenFn> =>
    listen<TaskItem>("task:updated", (e) => cb(e.payload)),
  onTaskRemoved: (cb: (id: string) => void): Promise<UnlistenFn> =>
    listen<string>("task:removed", (e) => cb(e.payload)),
  onTasksCleared: (cb: () => void): Promise<UnlistenFn> =>
    listen("tasks:cleared", () => cb()),
};
