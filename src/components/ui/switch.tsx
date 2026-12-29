import * as React from "react";
import * as SwitchPrimitives from "@radix-ui/react-switch";
import { cn } from "@/lib/utils";

export const Switch = React.forwardRef<
  React.ElementRef<typeof SwitchPrimitives.Root>,
  React.ComponentPropsWithoutRef<typeof SwitchPrimitives.Root>
>(({ className, ...props }, ref) => (
  <SwitchPrimitives.Root
    ref={ref}
    className={cn(
      "group peer inline-flex h-[20px] w-[40px] shrink-0 cursor-pointer items-center rounded-full border border-[var(--text-secondary)] bg-[var(--control-bg)] transition-colors duration-150 disabled:cursor-not-allowed disabled:opacity-40 data-[state=checked]:border-[var(--accent)] data-[state=checked]:bg-[var(--accent)]",
      className,
    )}
    {...props}
  >
    <SwitchPrimitives.Thumb
      className={cn(
        "pointer-events-none block h-3 w-3 translate-x-[3px] rounded-full bg-[var(--text-secondary)] transition-[transform,width,height,background-color] duration-150 group-hover:h-3.5 group-hover:w-3.5 group-hover:translate-x-[2px] data-[state=checked]:translate-x-[23px] data-[state=checked]:bg-[var(--accent-fg)] group-hover:data-[state=checked]:translate-x-[22px]",
      )}
    />
  </SwitchPrimitives.Root>
));
Switch.displayName = SwitchPrimitives.Root.displayName;
