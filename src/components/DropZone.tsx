import { useEffect, useRef, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderPlus, FilePlus2, Upload } from "lucide-react";
import { toast } from "sonner";
import { api, isTauri } from "@/lib/tauri";
import { cn } from "@/lib/utils";
import { t, type Lang } from "@/lib/i18n";

interface DropZoneProps {
  mode: "folder" | "file";
  title: string;
  hint: string;
  lang: Lang;
  onPathsSelected: (paths: string[]) => void;
}

const SUPPORTED_EXTS = [
  "cbz",
  "zip",
  "rar",
  "cbr",
  "pdf",
  "epub",
  "mobi",
  "7z",
  "cb7",
];

export function DropZone({ mode, title, hint, lang, onPathsSelected }: DropZoneProps) {
  const [dragging, setDragging] = useState(false);

  const handleIncoming = async (raw: string[]) => {
    if (raw.length === 0) return;
    if (!isTauri()) {
      onPathsSelected(raw);
      return;
    }

    try {
      const valid = await api.filterPaths(raw, mode);
      const ignored = raw.length - valid.length;
      if (valid.length === 0) {
        toast.warning(
          mode === "folder" ? t(lang, "dropInvalidFolder") : t(lang, "dropInvalidFile"),
        );
        return;
      }
      if (ignored > 0) {
        toast.info(t(lang, "dropIgnored", { n: ignored }));
      }
      onPathsSelected(valid);
    } catch (err) {
      toast.error(`${t(lang, "toastErrorPrefix")}${String(err)}`);
    }
  };

  const handlerRef = useRef(handleIncoming);
  handlerRef.current = handleIncoming;

  useEffect(() => {
    if (!isTauri()) return;
    let active = true;
    let unlisten: (() => void) | undefined;

    getCurrentWebview()
      .onDragDropEvent((event) => {
        if (!active) return;
        const payload = event.payload;
        if (payload.type === "over" || payload.type === "enter") {
          setDragging(true);
        } else if (payload.type === "leave") {
          setDragging(false);
        } else if (payload.type === "drop") {
          setDragging(false);
          handlerRef.current(payload.paths ?? []);
        }
      })
      .then((fn) => {
        if (active) {
          unlisten = fn;
        } else {
          fn();
        }
      })
      .catch(() => {});

    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  const handleBrowse = async () => {
    if (!isTauri()) {
      toast.info("Browser preview mode: native file dialog requires Tauri runtime");
      return;
    }

    try {
      const selected = await open({
        directory: mode === "folder",
        multiple: true,
        filters:
          mode === "file"
            ? [{ name: "Comics & Ebooks", extensions: SUPPORTED_EXTS }]
            : undefined,
      });

      if (!selected) return;
      const paths = Array.isArray(selected) ? selected : [selected];
      await handleIncoming(paths);
    } catch (err) {
      toast.error(`${t(lang, "toastErrorPrefix")}${String(err)}`);
    }
  };

  return (
    <button
      type="button"
      onClick={handleBrowse}
      className={cn(
        "card group relative flex w-full cursor-pointer flex-col items-center justify-center gap-2 rounded-[8px] border-[1.5px] border-dashed px-6 py-7 text-center transition-colors duration-120",
        dragging
          ? "border-[var(--accent)] bg-[var(--accent-soft)]"
          : "border-[var(--control-stroke-bottom)] hover:border-[var(--accent)] hover:bg-[var(--accent-soft)]",
      )}
    >
      <div className="flex h-8 w-8 items-center justify-center text-[var(--accent)]">
        {dragging ? (
          <Upload className="h-7 w-7" />
        ) : mode === "folder" ? (
          <FolderPlus className="h-7 w-7" />
        ) : (
          <FilePlus2 className="h-7 w-7" />
        )}
      </div>
      <div className="space-y-0.5">
        <p className="text-sm font-medium text-[var(--text-primary)]">
          {dragging ? t(lang, "dropOverlay") : title}
        </p>
        <p className="text-xs text-[var(--text-secondary)]">{hint}</p>
      </div>
    </button>
  );
}
