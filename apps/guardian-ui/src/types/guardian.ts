export type ContentType = "text" | "html" | "image" | "file_list" | "unknown";
export type RiskLevel = "none" | "low" | "medium" | "high" | "critical";

export type ProtectionAction =
  | { type: "allow" }
  | { type: "notify" }
  | { type: "ask_user" }
  | { type: "mask"; preserve_start: number; preserve_end: number; replacement: string }
  | { type: "replace"; replacement: string }
  | { type: "clear_after"; seconds: number }
  | { type: "clear_immediately" };

export type RuleMatcher =
  | { type: "exact"; value: string }
  | { type: "contains"; value: string }
  | { type: "regex"; pattern: string }
  | { type: "builtin"; name: string };

export interface RuleConditions {
  content_types: ContentType[];
  min_length?: number;
  max_length?: number;
  case_sensitive: boolean;
}

export interface Rule {
  id: string;
  name: string;
  description?: string | null;
  enabled: boolean;
  priority: number;
  matcher: RuleMatcher;
  conditions: RuleConditions;
  action: ProtectionAction;
  risk_level: RiskLevel;
}

export interface MatchedRule {
  rule_id: string;
  rule_name: string;
  risk_level: RiskLevel;
  action: ProtectionAction;
  priority: number;
}

export interface RuleEvaluationError {
  rule_id: string;
  message: string;
}

export interface ProtectionDecision {
  allowed: boolean;
  risk_level: RiskLevel;
  action: ProtectionAction;
  matched_rules: MatchedRule[];
  safe_preview: string | null;
  reason: string;
  evaluation_errors: RuleEvaluationError[];
}

export interface PlatformCapabilities {
  platform: string;
  can_read_text: boolean;
  can_write_text: boolean;
  can_clear: boolean;
  can_listen_background: boolean;
  can_notify: boolean;
  supports_sensitive_clipboard_flag: boolean;
  limitations: string[];
}

export interface RuleValidationResponse {
  valid: boolean;
  issues: Array<{ field: string; message: string }>;
}
