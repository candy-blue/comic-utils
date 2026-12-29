import { FileArchive, Folder, Trash2, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { basename, dirname, formatBytes } from "@/lib/utils";
import type { PathMeta } from "@/lib/tauri";
import { t, type Lang } from "@/lib/i18n";

interface FileListProps {
  paths: string[];
  mode: "folder" | "file";
  lang: Lang;
  meta?: Record<string, PathMeta>;
  onRemove: (path: string) => void;
  onClear: () => void;
}

export function FileList({
  paths,
  mode,
  lang,
  meta,
  onRemove,
  onClear,
}: FileListProps) {
  if (paths.length === 0) return null;

  const renderMeta = (p: string) => {
    const m = meta?.[p];
    if (!m) return null;

    if (mode === "folder") {
      if (m.archiveCount === 0) {
        return (
          <span className="shrink-0 text-xs text-[var(--caution)]">
            {t(lang, "metaNoImages")}
          </span>
        );
      }
      const parts: string[] = [];
      if (m.archiveCount > 1) {
        parts.push(t(lang, "metaArchives", { n: m.archiveCount }));
      }
      parts.push(t(lang, "metaImages", { n: m.imageCount }));
      parts.push(formatBytes(m.sizeBytes));
      return (
        <span className="shrink-0 text-xs tabular-nums text-[var(--text-tertiary)]">
          {parts.join(" · ")}
        </span>
      );
    }

    return (
      <span className="shrink-0 text-xs tabular-nums text-[var(--text-tertiary)]">
        {formatBytes(m.sizeBytes)}
      </span>
    );
  };

  return (
    <div className="card flex flex-col overflow-hidden">
      <div className="flex items-center justify-between border-b border-[var(--divider)] px-4 py-2">
        <div className="flex items-center gap-2">
          <span className="text-xs font-semibold text-[var(--text-primary)]">
            {t(lang, "fileListTitle")}
          </span>
          <Badge variant="neutral">{t(lang, "fileListCount", { n: paths.length })}</Badge>
        </div>
        <Button variant="subtle" size="sm" onClick={onClear}>
          <Trash2 className="h-3.5 w-3.5" />
          {t(lang, "fileListClear")}
        </Button>
      </div>

      <ul className="fluent-scroll max-h-[264px] divide-y divide-[var(--divider)]">
        {paths.map((p) => (
          <li
            key={p}
            className="group flex h-11 items-center justify-between gap-3 px-4 transition-colors hover:bg-[var(--subtle-hover)]"
          >
            <div className="flex min-w-0 items-center gap-3">
              {mode === "folder" ? (
                <Folder className="h-4 w-4 shrink-0 text-[var(--accent)]" />
              ) : (
                <FileArchive className="h-4 w-4 shrink-0 text-[var(--accent)]" />
              )}
              <div className="min-w-0">
                <div className="truncate text-sm leading-tight text-[var(--text-primary)]">
                  {basename(p)}
                </div>
                <div
                  className="truncate text-xs leading-tight text-[var(--text-tertiary)]"
                  title={p}
                >
                  {dirname(p) || p}
                </div>
              </div>
            </div>

            <div className="flex shrink-0 items-center gap-2">
              {renderMeta(p)}
              <Button
                variant="subtle"
                size="icon"
                className="h-7 w-7 opacity-0 transition-opacity group-hover:opacity-100 group-focus-within:opacity-100 focus-visible:opacity-100"
                onClick={() => onRemove(p)}
                aria-label="Remove"
              >
                <X className="h-3.5 w-3.5" />
              </Button>
            </div>
          </li>
        ))}
      </ul>
    </div>
  );
}
