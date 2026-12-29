import * as React from "react";
import { HelpCircle } from "lucide-react";
import { cn } from "@/lib/utils";

interface ProgressProps {
  value: number;
  variant?: "accent" | "success" | "critical" | "caution";
  className?: string;
}

export function Progress({ value, variant = "accent", className }: ProgressProps) {
  const clamped = Math.max(0, Math.min(100, value));
  const colorMap: Record<NonNullable<ProgressProps["variant"]>, string> = {
    accent: "var(--accent)",
    success: "var(--success)",
    critical: "var(--critical)",
    caution: "var(--caution)",
  };

  return (
    <div
      className={cn("relative flex h-[3px] w-full items-center", className)}
      role="progressbar"
      aria-valuenow={clamped}
      aria-valuemin={0}
      aria-valuemax={100}
    >
      <div className="h-[1px] w-full rounded-full bg-[var(--text-tertiary)]/50" />
      <div
        className="absolute left-0 h-[3px] rounded-full transition-[width] duration-200 ease-out"
        style={{
          width: `${clamped}%`,
          backgroundColor: colorMap[variant],
        }}
      />
    </div>
  );
}

interface SettingGroupProps {
  title: string;
  children: React.ReactNode;
}

export function SettingGroup({ title, children }: SettingGroupProps) {
  return (
    <section className="space-y-2">
      <h3 className="text-sm font-semibold text-[var(--text-primary)]">{title}</h3>
      <div className="flex flex-col gap-1">{children}</div>
    </section>
  );
}

interface SettingCardProps {
  icon: React.ReactNode;
  title: string;
  description?: string;
  selectableDescription?: boolean;
  tooltip?: string;
  children?: React.ReactNode;
}

export function SettingCard({
  icon,
  title,
  description,
  selectableDescription = false,
  tooltip,
  children,
}: SettingCardProps) {
  const tooltipId = React.useId();

  return (
    <div className="card flex min-h-[68px] items-center justify-between gap-4 px-4 py-3">
      <div className="flex min-w-0 items-center gap-4">
        <div className="flex h-5 w-5 shrink-0 items-center justify-center text-[var(--text-primary)]">
          {icon}
        </div>
        <div className="min-w-0">
          <div className="flex items-center gap-1.5">
            <span className="truncate text-sm text-[var(--text-primary)]">{title}</span>
            {tooltip && (
              <div className="group/tip relative inline-flex shrink-0 items-center">
                <button
                  type="button"
                  aria-describedby={tooltipId}
                  aria-label={tooltip}
                  className="inline-flex h-4 w-4 cursor-help items-center justify-center rounded-full text-[var(--text-tertiary)] transition-colors hover:text-[var(--text-primary)] focus-visible:text-[var(--text-primary)]"
                >
                  <HelpCircle className="h-[15px] w-[15px]" />
                </button>
                <div
                  id={tooltipId}
                  role="tooltip"
                  className="pointer-events-none absolute bottom-full left-0 z-50 mb-2 w-72 whitespace-pre-line rounded-[6px] border border-[var(--flyout-stroke)] bg-[var(--flyout-bg)] px-3 py-2 text-xs leading-relaxed text-[var(--text-primary)] opacity-0 transition-opacity duration-150 group-hover/tip:pointer-events-auto group-hover/tip:opacity-100 group-focus-within/tip:opacity-100"
                  style={{ boxShadow: "var(--flyout-shadow)" }}
                >
                  {tooltip}
                </div>
              </div>
            )}
          </div>
          {description && (
            <div
              className={cn(
                "mt-0.5 line-clamp-2 text-xs text-[var(--text-secondary)]",
                selectableDescription && "selectable break-all",
              )}
            >
              {description}
            </div>
          )}
        </div>
      </div>
      <div className="flex shrink-0 items-center gap-2">{children}</div>
    </div>
  );
}
