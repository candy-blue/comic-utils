import { create } from "zustand";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, isTauri, type AppSettings } from "@/lib/tauri";
import { t, type Lang } from "@/lib/i18n";

const DEFAULT_SETTINGS: AppSettings = {
  language: "zh",
  theme: "system",
  windowMaterial: "solid",
  packFormat: "cbz",
  packRecursive: true,
  convertFormat: "cbz",
  concurrentTasks: 2,
  conflictPolicy: "rename",
  extractMode: "preserve",
  notifyOnComplete: true,
  autoCheckUpdate: true,
};

function applyThemeToDocument(theme: AppSettings["theme"]) {
  const meta = document.querySelector('meta[name="color-scheme"]') as HTMLMetaElement | null;
  const scheme = theme === "system" ? "light dark" : theme;
  if (meta) {
    meta.content = scheme;
  }

  try {
    if (theme === "system") {
      localStorage.removeItem("color-scheme");
    } else {
      localStorage.setItem("color-scheme", theme);
    }
  } catch {
    // Ignore storage errors
  }

  const prefersDark =
    typeof window !== "undefined" &&
    window.matchMedia?.("(prefers-color-scheme: dark)").matches;
  const isDark = theme === "dark" || (theme === "system" && prefersDark);
  document.documentElement.classList.toggle("dark", isDark);

  if (isTauri()) {
    const winTheme = theme === "system" ? null : theme;
    getCurrentWindow()
      .setTheme(winTheme)
      .catch(() => {});
  }
}

function applyLanguage(lang: Lang) {
  document.documentElement.lang = lang === "en" ? "en" : "zh-CN";
  if (isTauri()) {
    getCurrentWindow()
      .setTitle(t(lang, "windowTitle"))
      .catch(() => {});
  }
}

interface SettingsState {
  settings: AppSettings;
  loaded: boolean;
  systemIsDark: boolean;
  init: () => Promise<void>;
  update: (patch: Partial<AppSettings>) => Promise<void>;
}

let mediaListenerBound = false;

export const useSettingsStore = create<SettingsState>((set, get) => ({
  settings: DEFAULT_SETTINGS,
  loaded: false,
  systemIsDark:
    typeof window !== "undefined" &&
    window.matchMedia?.("(prefers-color-scheme: dark)").matches,

  init: async () => {
    if (!mediaListenerBound && typeof window !== "undefined" && window.matchMedia) {
      mediaListenerBound = true;
      const mq = window.matchMedia("(prefers-color-scheme: dark)");
      mq.addEventListener("change", (ev) => {
        set({ systemIsDark: ev.matches });
        if (get().settings.theme === "system") {
          applyThemeToDocument("system");
        }
      });
    }

    if (!isTauri()) {
      applyThemeToDocument(get().settings.theme);
      applyLanguage(get().settings.language);
      set({ loaded: true });
      return;
    }

    try {
      const loaded = await api.getSettings();
      applyThemeToDocument(loaded.theme);
      applyLanguage(loaded.language);
      set({ settings: loaded, loaded: true });
    } catch {
      applyThemeToDocument(DEFAULT_SETTINGS.theme);
      applyLanguage(DEFAULT_SETTINGS.language);
      set({ loaded: true });
    }
  },

  update: async (patch) => {
    const next: AppSettings = { ...get().settings, ...patch };
    set({ settings: next });
    if (patch.theme !== undefined) {
      applyThemeToDocument(next.theme);
    }
    if (patch.language !== undefined) {
      applyLanguage(next.language);
    }
    if (isTauri()) {
      try {
        const saved = await api.updateSettings(next);
        set({ settings: saved });
      } catch (err) {
        console.error("Failed to persist settings", err);
      }
    }
  },
}));
