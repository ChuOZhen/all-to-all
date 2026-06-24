/**
 * Button — Reusable button primitive.
 * CLAUDE.md §6 — uses design tokens, Tailwind utility classes only.
 */

import type { ButtonHTMLAttributes } from "react";

type Variant = "primary" | "secondary" | "ghost" | "danger";
type Size = "sm" | "md" | "lg";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: Variant;
  size?: Size;
}

const variantClasses: Record<Variant, string> = {
  primary:
    "bg-primary hover:bg-primary-container text-on-primary shadow-md hover:brightness-110 active:scale-95",
  secondary:
    "bg-secondary-container text-on-secondary-container hover:brightness-110 active:scale-95",
  ghost:
    "text-on-surface-variant hover:bg-surface-container-high active:opacity-80",
  danger:
    "bg-error text-on-error hover:brightness-110 active:scale-95",
};

const sizeClasses: Record<Size, string> = {
  sm: "px-sm py-1 text-body-sm rounded",
  md: "px-md py-sm text-body-md rounded-lg",
  lg: "px-xl py-md text-body-md rounded-lg font-bold",
};

export function Button({
  variant = "primary",
  size = "md",
  className = "",
  children,
  ...props
}: ButtonProps) {
  return (
    <button
      className={`flex items-center gap-md transition-all cursor-pointer outline-none ${variantClasses[variant]} ${sizeClasses[size]} ${className}`}
      {...props}
    >
      {children}
    </button>
  );
}
