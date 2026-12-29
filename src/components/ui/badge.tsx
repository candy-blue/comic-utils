import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const badgeVariants = cva(
  "inline-flex h-5 items-center gap-1 rounded-full px-2 text-xs font-normal whitespace-nowrap",
  {
    variants: {
      variant: {
        neutral: "bg-[var(--subtle-selected)] text-[var(--text-secondary)]",
        accent: "bg-[var(--accent-soft)] text-[var(--accent)]",
        success: "bg-[var(--success-soft)] text-[var(--success)]",
        caution: "bg-[var(--caution-soft)] text-[var(--caution)]",
        critical: "bg-[var(--critical-soft)] text-[var(--critical)]",
      },
    },
    defaultVariants: {
      variant: "neutral",
    },
  },
);

export interface BadgeProps
  extends React.HTMLAttributes<HTMLSpanElement>,
    VariantProps<typeof badgeVariants> {}

export function Badge({ className, variant, ...props }: BadgeProps) {
  return <span className={cn(badgeVariants({ variant }), className)} {...props} />;
}
