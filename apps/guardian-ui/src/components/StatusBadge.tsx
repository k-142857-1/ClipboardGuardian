import type { ReactNode } from "react";

interface StatusBadgeProps {
  tone: "neutral" | "safe" | "warn" | "danger";
  children: ReactNode;
}

export function StatusBadge({ tone, children }: StatusBadgeProps) {
  return <span className={`status-badge status-badge--${tone}`}>{children}</span>;
}
