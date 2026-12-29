import { useState } from "react";
import {
  Menu,
  Home,
  FolderArchive,
  RefreshCw,
  ImageDown,
  ListChecks,
  Settings,
  Info,
} from "lucide-react";
import { cn } from "@/lib/utils";
import { t, type Lang } from "@/lib/i18n";

export type PageRoute =
  | "home"
  | "pack"
  | "convert"
  | "extract"
  | "tasks"
  | "settings"
  | "about";

interface AppShellProps {
  activeRoute: PageRoute;
  onNavigate: (route: PageRoute) => void;
  lang: Lang;
  activeTaskCount: number;
  children: React.ReactNode;
}

export function AppShell({
  activeRoute,
  onNavigate,
  lang,
  activeTaskCount,
  children,
}: AppShellProps) {
  const [collapsed, setCollapsed] = useState<boolean>(() => {
    try {
      return localStorage.getItem("sidebar-collapsed") === "true";
    } catch {
      return false;
    }
  });

  const toggleSidebar = () => {
    setCollapsed((prev) => {
      const next = !prev;
      try {
        localStorage.setItem("sidebar-collapsed", String(next));
      } catch {
        // Ignore storage errors
      }
      return next;
    });
  };

  const toggleLabel = collapsed
    ? t(lang, "navToggleExpand")
    : t(lang, "navToggleCollapse");

  const mainItems: Array<{
    id: PageRoute;
    label: string;
    icon: React.ReactNode;
    badge?: number;
  }> = [
    { id: "home", label: t(lang, "navHome"), icon: <Home className="h-4 w-4" /> },
    { id: "pack", label: t(lang, "navPack"), icon: <FolderArchive className="h-4 w-4" /> },
    { id: "convert", label: t(lang, "navConvert"), icon: <RefreshCw className="h-4 w-4" /> },
    { id: "extract", label: t(lang, "navExtract"), icon: <ImageDown className="h-4 w-4" /> },
    {
      id: "tasks",
      label: t(lang, "navTasks"),
      icon: <ListChecks className="h-4 w-4" />,
      badge: activeTaskCount > 0 ? activeTaskCount : undefined,
    },
  ];

  const bottomItems: Array<{ id: PageRoute; label: string; icon: React.ReactNode }> = [
    { id: "settings", label: t(lang, "navSettings"), icon: <Settings className="h-4 w-4" /> },
    { id: "about", label: t(lang, "navAbout"), icon: <Info className="h-4 w-4" /> },
  ];

  const renderNavItem = (item: {
    id: PageRoute;
    label: string;
    icon: React.ReactNode;
    badge?: number;
  }) => {
    const active = activeRoute === item.id;
    return (
      <button
        key={item.id}
        type="button"
        onClick={() => onNavigate(item.id)}
        title={collapsed ? item.label : undefined}
        aria-label={item.label}
        aria-current={active ? "page" : undefined}
        className={cn(
          "relative mx-1 flex h-9 cursor-pointer items-center overflow-hidden rounded-[4px] text-sm transition-colors duration-120",
          active
            ? "bg-[var(--subtle-selected)] font-medium text-[var(--text-primary)]"
            : "text-[var(--text-secondary)] hover:bg-[var(--subtle-hover)] hover:text-[var(--text-primary)] active:bg-[var(--subtle-pressed)]",
        )}
      >
        {active && (
          <span className="absolute left-0 top-1/2 h-4 w-[3px] -translate-y-1/2 rounded-full bg-[var(--accent)]" />
        )}

        {/* Fixed 44px icon slot so icons never shift horizontally during collapse/expand */}
        <span className="relative flex h-9 w-11 shrink-0 items-center justify-center">
          <span className={cn(active && "text-[var(--accent)]")}>{item.icon}</span>
          {collapsed && item.badge !== undefined && (
            <span className="absolute right-1.5 top-1 inline-flex h-3.5 min-w-3.5 items-center justify-center rounded-full bg-[var(--accent)] px-1 text-[9px] font-semibold leading-none text-[var(--accent-fg)]">
              {item.badge}
            </span>
          )}
        </span>

        <span
          className={cn(
            "flex min-w-0 flex-1 items-center justify-between pr-3 transition-opacity duration-150",
            collapsed ? "pointer-events-none opacity-0" : "opacity-100",
          )}
        >
          <span className="truncate whitespace-nowrap">{item.label}</span>
          {!collapsed && item.badge !== undefined && (
            <span className="inline-flex h-4 min-w-4 shrink-0 items-center justify-center rounded-full bg-[var(--accent)] px-1 text-[10px] font-semibold leading-none text-[var(--accent-fg)]">
              {item.badge}
            </span>
          )}
        </span>
      </button>
    );
  };

  return (
    <div className="flex h-full w-full overflow-hidden">
      {/* Win11 NavigationView pane (transparent so Mica shows through) */}
      <aside
        className={cn(
          "flex shrink-0 flex-col overflow-hidden bg-transparent py-2 transition-[width] duration-200 ease-out",
          collapsed ? "w-[52px]" : "w-[248px]",
        )}
      >
        {/* Top hamburger toggle + brand */}
        <div className="mb-1 flex h-11 items-center">
          <button
            type="button"
            onClick={toggleSidebar}
            aria-expanded={!collapsed}
            aria-label={toggleLabel}
            title={toggleLabel}
            className="mx-1 flex h-9 w-11 shrink-0 cursor-pointer items-center justify-center rounded-[4px] text-[var(--text-primary)] transition-colors duration-120 hover:bg-[var(--subtle-hover)] active:bg-[var(--subtle-pressed)]"
          >
            <Menu className="h-4 w-4" />
          </button>

          <div
            className={cn(
              "flex min-w-0 items-center gap-2.5 overflow-hidden pr-3 transition-opacity duration-150",
              collapsed ? "pointer-events-none opacity-0" : "opacity-100",
            )}
          >
            <img
              src="/icon.png"
              alt="Comic Utils"
              className="h-5 w-5 shrink-0 rounded-[4px]"
              draggable={false}
            />
            <span className="truncate whitespace-nowrap text-sm font-semibold text-[var(--text-primary)]">
              {t(lang, "appName")}
            </span>
          </div>
        </div>

        <nav className="flex flex-1 flex-col gap-0.5">{mainItems.map(renderNavItem)}</nav>

        <div className="mt-2 flex flex-col gap-0.5 border-t border-[var(--divider)] pt-2">
          {bottomItems.map(renderNavItem)}
        </div>
      </aside>

      {/* Main layered content surface */}
      <div
        className="min-w-0 flex-1 overflow-hidden rounded-tl-lg border-l border-t border-[var(--layer-stroke)]"
        style={{ backgroundColor: "var(--layer-bg)" }}
      >
        <main className="fluent-scroll h-full [contain:layout_paint]">
          <div className="mx-auto flex min-h-full w-full max-w-[1000px] flex-col px-9 pt-8 pb-8">
            {children}
          </div>
        </main>
      </div>
    </div>
  );
}
