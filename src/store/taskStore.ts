import { create } from "zustand";
import { api, events, isTauri, type TaskItem } from "@/lib/tauri";

interface TaskState {
  tasks: TaskItem[];
  initialized: boolean;
  init: () => Promise<void>;
  upsert: (task: TaskItem) => void;
  remove: (id: string) => void;
  clear: () => void;
}

let listenersBound = false;

export const useTaskStore = create<TaskState>((set, get) => ({
  tasks: [],
  initialized: false,

  init: async () => {
    if (!isTauri()) {
      set({ initialized: true });
      return;
    }

    try {
      const list = await api.listTasks();
      set({ tasks: list, initialized: true });
    } catch {
      set({ initialized: true });
    }

    if (listenersBound) return;
    listenersBound = true;

    events.onTaskAdded((task) => get().upsert(task));
    events.onTaskUpdated((task) => get().upsert(task));
    events.onTaskRemoved((id) => get().remove(id));
    events.onTasksCleared(() => get().clear());
  },

  upsert: (task) => {
    set((state) => {
      const idx = state.tasks.findIndex((t) => t.id === task.id);
      if (idx === -1) {
        return { tasks: [task, ...state.tasks] };
      }
      const next = state.tasks.slice();
      next[idx] = task;
      return { tasks: next };
    });
  },

  remove: (id) => {
    set((state) => ({
      tasks: state.tasks.filter((t) => t.id !== id),
    }));
  },

  clear: () => set({ tasks: [] }),
}));
