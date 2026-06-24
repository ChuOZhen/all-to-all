/**
 * Select — Reusable select primitive.
 * CLAUDE.md §6 — styled to match UI.html format selectors.
 */

import type { SelectHTMLAttributes } from "react";

interface SelectProps extends SelectHTMLAttributes<HTMLSelectElement> {
  variant?: "default" | "lg";
}

const baseClasses =
  "bg-surface border border-outline-variant focus:border-primary focus:ring-0 outline-none transition-colors";

const sizeClasses = {
  default: "rounded px-sm py-1 text-body-sm",
  lg: "rounded-lg px-md py-sm text-body-md min-w-[120px]",
};

export function Select({
  variant = "default",
  className = "",
  children,
  ...props
}: SelectProps) {
  return (
    <select
      className={`${baseClasses} ${sizeClasses[variant]} ${className}`}
      {...props}
    >
      {children}
    </select>
  );
}
