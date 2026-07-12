import { invoke } from "@tauri-apps/api/core";
import type {
  PlatformCapabilities,
  ProtectionDecision,
  Rule,
  RuleValidationResponse
} from "../types/guardian";
import { loadCustomRules } from "./local-data";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

const runningInTauri = () =>
  typeof window !== "undefined" && typeof window.__TAURI_INTERNALS__ !== "undefined";

export async function scanText(text: string): Promise<ProtectionDecision> {
  const customRules = await loadCustomRules();
  if (runningInTauri()) {
    return invoke<ProtectionDecision>("scan_text", { text, customRules });
  }
  return fallbackScan(text, customRules);
}

export async function getDefaultRules(): Promise<Rule[]> {
  if (runningInTauri()) {
    return invoke<Rule[]>("get_default_rules");
  }
  return fallbackRules;
}

export async function validateRule(rule: Rule): Promise<RuleValidationResponse> {
  if (runningInTauri()) {
    return invoke<RuleValidationResponse>("validate_rule", { rule });
  }

  const issues: RuleValidationResponse["issues"] = [
    !rule.id.trim() ? { field: "id", message: "规则 ID 不能为空" } : null,
    !rule.id.startsWith("custom.")
      ? { field: "id", message: "自定义规则 ID 必须以 custom. 开头" }
      : null,
    !rule.name.trim() ? { field: "name", message: "规则名称不能为空" } : null,
    matcherValue(rule).trim().length === 0
      ? { field: "matcher", message: "匹配内容不能为空" }
      : null
  ].filter((issue): issue is NonNullable<typeof issue> => issue !== null);

  if (rule.matcher.type === "regex") {
    try {
      new RegExp(rule.matcher.pattern);
    } catch {
      issues.push({ field: "matcher.pattern", message: "正则表达式无效" });
    }
  }

  return { valid: issues.length === 0, issues };
}

export async function getPlatformCapabilities(): Promise<PlatformCapabilities> {
  if (runningInTauri()) {
    return invoke<PlatformCapabilities>("get_platform_capabilities");
  }

  return {
    platform: "web-preview",
    can_read_text: false,
    can_write_text: false,
    can_clear: false,
    can_listen_background: false,
    can_notify: false,
    supports_sensitive_clipboard_flag: false,
    limitations: ["浏览器预览模式不会访问系统剪贴板，仅用于界面调试。"]
  };
}

const fallbackRules: Rule[] = [
  {
    id: "builtin.jwt",
    name: "JWT 格式",
    enabled: true,
    priority: 70,
    matcher: { type: "builtin", name: "jwt" },
    conditions: { content_types: ["text"], max_length: 32768, case_sensitive: true },
    action: { type: "mask", preserve_start: 6, preserve_end: 4, replacement: "••••" },
    risk_level: "high"
  },
  {
    id: "builtin.database_url",
    name: "数据库连接字符串",
    enabled: true,
    priority: 95,
    matcher: { type: "builtin", name: "database_url" },
    conditions: { content_types: ["text"], max_length: 65536, case_sensitive: false },
    action: { type: "clear_after", seconds: 15 },
    risk_level: "critical"
  },
  {
    id: "builtin.email",
    name: "电子邮箱",
    enabled: true,
    priority: 30,
    matcher: { type: "builtin", name: "email" },
    conditions: { content_types: ["text"], max_length: 32768, case_sensitive: false },
    action: { type: "notify" },
    risk_level: "medium"
  }
];

function fallbackScan(text: string, customRules: Rule[]): ProtectionDecision {
  const normalized = text.trim().replace(/\s+/g, " ");
  const matched = [...fallbackRules, ...customRules].filter((rule) => {
    if (!rule.enabled || !normalized) return false;
    if (rule.id === "builtin.jwt") {
      return /\b[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{8,}\b/.test(normalized);
    }
    if (rule.id === "builtin.database_url") {
      return /\b(postgres|postgresql|mysql|mariadb|mongodb|redis):\/\/\S+/i.test(normalized);
    }
    if (rule.id === "builtin.email") {
      return /\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b/i.test(normalized);
    }
    return customRuleMatches(rule, normalized);
  });

  if (matched.length === 0) {
    return {
      allowed: true,
      risk_level: "none",
      action: { type: "allow" },
      matched_rules: [],
      safe_preview: null,
      reason: "未命中预览规则",
      evaluation_errors: []
    };
  }

  const strongest = [...matched].sort(
    (left, right) =>
      actionSeverity(right.action.type) - actionSeverity(left.action.type) ||
      right.priority - left.priority
  )[0];
  const riskLevel = [...matched].sort(
    (left, right) => riskSeverity(right.risk_level) - riskSeverity(left.risk_level)
  )[0].risk_level;
  return {
    allowed: strongest.action.type === "allow" || strongest.action.type === "notify",
    risk_level: riskLevel,
    action: strongest.action,
    matched_rules: matched.map((rule) => ({
      rule_id: rule.id,
      rule_name: rule.name,
      risk_level: rule.risk_level,
      action: rule.action,
      priority: rule.priority
    })),
    safe_preview: makeSafePreview(normalized),
    reason: "浏览器预览模式命中本地示例规则",
    evaluation_errors: []
  };
}

function customRuleMatches(rule: Rule, text: string) {
  const candidate = rule.conditions.case_sensitive ? text : text.toLocaleLowerCase();
  switch (rule.matcher.type) {
    case "exact": {
      const value = rule.conditions.case_sensitive
        ? rule.matcher.value
        : rule.matcher.value.toLocaleLowerCase();
      return candidate === value;
    }
    case "contains": {
      const value = rule.conditions.case_sensitive
        ? rule.matcher.value
        : rule.matcher.value.toLocaleLowerCase();
      return candidate.includes(value);
    }
    case "regex": {
      if (text.length > (rule.conditions.max_length ?? 16_384)) return false;
      try {
        return new RegExp(rule.matcher.pattern, rule.conditions.case_sensitive ? "" : "i").test(text);
      } catch {
        return false;
      }
    }
    case "builtin":
      return false;
  }
}

function matcherValue(rule: Rule) {
  switch (rule.matcher.type) {
    case "exact":
    case "contains":
      return rule.matcher.value;
    case "regex":
      return rule.matcher.pattern;
    case "builtin":
      return rule.matcher.name;
  }
}

function actionSeverity(action: string) {
  return ["allow", "notify", "ask_user", "mask", "replace", "clear_after", "clear_immediately"].indexOf(
    action
  );
}

function riskSeverity(risk: string) {
  return ["none", "low", "medium", "high", "critical"].indexOf(risk);
}

function makeSafePreview(value: string) {
  if (value.length <= 4) return `${value.length} chars redacted`;
  return `${value.slice(0, 2)}…${value.slice(-2)} (${value.length} chars redacted)`;
}
