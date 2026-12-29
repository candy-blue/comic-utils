import { create } from "zustand";
import type { PathMeta, TaskOperation } from "@/lib/tauri";

interface QueueState {
  paths: Record<TaskOperation, string[]>;
  outputDirs: Record<TaskOperation, string | null>;
  meta: Record<string, PathMeta>;
  add: (key: TaskOperation, incoming: string[]) => void;
  remove: (key: TaskOperation, path: string) => void;
  clear: (key: TaskOperation) => void;
  setOutputDir: (key: TaskOperation, dir: string | null) => void;
  setMeta: (items: PathMeta[]) => void;
}

export const useQueueStore = create<QueueState>((set) => ({
  paths: { pack: [], convert: [], extract: [] },
  outputDirs: { pack: null, convert: null, extract: null },
  meta: {},

  add: (key, incoming) =>
    set((state) => {
      const prev = state.paths[key];
      const seen = new Set(prev);
      const next = [...prev];
      for (const p of incoming) {
        if (!seen.has(p)) {
          seen.add(p);
          next.push(p);
        }
      }
      return { paths: { ...state.paths, [key]: next } };
    }),

  remove: (key, path) =>
    set((state) => {
      const nextMeta = { ...state.meta };
      delete nextMeta[path];
      return {
        paths: {
          ...state.paths,
          [key]: state.paths[key].filter((item) => item !== path),
        },
        meta: nextMeta,
      };
    }),

  clear: (key) =>
    set((state) => {
      const nextMeta = { ...state.meta };
      for (const p of state.paths[key]) {
        delete nextMeta[p];
      }
      return {
        paths: { ...state.paths, [key]: [] },
        meta: nextMeta,
      };
    }),

  setOutputDir: (key, dir) =>
    set((state) => ({
      outputDirs: { ...state.outputDirs, [key]: dir },
    })),

  setMeta: (items) =>
    set((state) => {
      const nextMeta = { ...state.meta };
      for (const item of items) {
        nextMeta[item.path] = item;
      }
      return { meta: nextMeta };
    }),
}));
