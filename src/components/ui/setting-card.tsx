import * as React from "react";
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
  children?: React.ReactNode;
}

export function SettingCard({
  icon,
  title,
  description,
  selectableDescription = false,
  children,
}: SettingCardProps) {
  return (
    <div className="card flex min-h-[68px] items-center justify-between gap-4 px-4 py-3">
      <div className="flex min-w-0 items-center gap-4">
        <div className="flex h-5 w-5 shrink-0 items-center justify-center text-[var(--text-primary)]">
          {icon}
        </div>
        <div className="min-w-0">
          <div className="truncate text-sm text-[var(--text-primary)]">{title}</div>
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
