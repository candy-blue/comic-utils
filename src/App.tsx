import { useEffect, useState } from "react";
import { Toaster, toast } from "sonner";
import { AppShell, type PageRoute } from "@/components/AppShell";
import { HomePage } from "@/pages/HomePage";
import { PackPage } from "@/pages/PackPage";
import { ConvertPage } from "@/pages/ConvertPage";
import { ExtractPage } from "@/pages/ExtractPage";
import { TaskPage } from "@/pages/TaskPage";
import { SettingsPage } from "@/pages/SettingsPage";
import { AboutPage } from "@/pages/AboutPage";
import { useSettingsStore } from "@/store/settingsStore";
import { useTaskStore } from "@/store/taskStore";
import { api, isTauri } from "@/lib/tauri";
import { t } from "@/lib/i18n";

export default function App() {
  const [route, setRoute] = useState<PageRoute>("home");
  const { settings, loaded, init: initSettings } = useSettingsStore();
  const tasks = useTaskStore((s) => s.tasks);
  const initTasks = useTaskStore((s) => s.init);

  useEffect(() => {
    initSettings();
    initTasks();

    if (isTauri()) {
      api
        .getWindowEffect()
        .then((effect) => {
          document.documentElement.classList.toggle("has-backdrop", effect !== "none");
        })
        .catch(() => {});
    }
  }, [initSettings, initTasks]);

  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const onResize = () => {
      document.documentElement.classList.add("is-resizing");
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => {
        document.documentElement.classList.remove("is-resizing");
      }, 120);
    };
    window.addEventListener("resize", onResize, { passive: true });
    return () => {
      window.removeEventListener("resize", onResize);
      if (timer) clearTimeout(timer);
      document.documentElement.classList.remove("is-resizing");
    };
  }, []);

  useEffect(() => {
    if (!loaded || !settings.autoCheckUpdate || !isTauri()) return;
    const timer = setTimeout(() => {
      api
        .checkForUpdates()
        .then((info) => {
          if (info.hasUpdate) {
            toast.info(t(settings.language, "aboutNewVersion", { latest: info.latestVersion }));
          }
        })
        .catch(() => {});
    }, 2500);
    return () => clearTimeout(timer);
  }, [loaded, settings.autoCheckUpdate, settings.language]);

  const activeTaskCount = tasks.filter(
    (item) => item.status === "running" || item.status === "pending",
  ).length;

  const lang = settings.language;

  return (
    <>
      <AppShell
        activeRoute={route}
        onNavigate={setRoute}
        lang={lang}
        activeTaskCount={activeTaskCount}
      >
        {route === "home" && <HomePage lang={lang} onNavigate={setRoute} />}
        {route === "pack" && (
          <PackPage lang={lang} onGoTasks={() => setRoute("tasks")} />
        )}
        {route === "convert" && (
          <ConvertPage lang={lang} onGoTasks={() => setRoute("tasks")} />
        )}
        {route === "extract" && (
          <ExtractPage lang={lang} onGoTasks={() => setRoute("tasks")} />
        )}
        {route === "tasks" && <TaskPage lang={lang} />}
        {route === "settings" && <SettingsPage lang={lang} />}
        {route === "about" && <AboutPage lang={lang} />}
      </AppShell>
      <Toaster
        position="bottom-right"
        theme={settings.theme}
        toastOptions={{
          style: {
            background: "var(--flyout-bg)",
            color: "var(--text-primary)",
            border: "1px solid var(--flyout-stroke)",
            borderRadius: "8px",
            boxShadow: "var(--flyout-shadow)",
            fontFamily: "inherit",
            fontSize: "13px",
          },
        }}
      />
    </>
  );
}
