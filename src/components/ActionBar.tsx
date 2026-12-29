import { Play } from "lucide-react";
import { Button } from "@/components/ui/button";
import { t, type Lang } from "@/lib/i18n";

interface ActionBarProps {
  count: number;
  summary?: string;
  label: string;
  busy: boolean;
  lang: Lang;
  onStart: () => void;
}

export function ActionBar({
  count,
  summary,
  label,
  busy,
  lang,
  onStart,
}: ActionBarProps) {
  return (
    <div
      className="sticky bottom-0 -mx-9 -mb-8 mt-auto flex items-center justify-between gap-4 border-t border-[var(--divider)] px-9 py-3 backdrop-blur-xl"
      style={{ backgroundColor: "var(--action-bar-bg)" }}
    >
      <span className="text-sm tabular-nums text-[var(--text-secondary)]">
        {count > 0
          ? summary || t(lang, "actionBarCount", { n: count })
          : t(lang, "actionBarEmpty")}
      </span>
      <Button variant="accent" disabled={count === 0 || busy} onClick={onStart}>
        <Play className="h-3.5 w-3.5" />
        {label}
      </Button>
    </div>
  );
}
