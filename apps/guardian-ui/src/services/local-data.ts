import { invoke } from "@tauri-apps/api/core";
import type { Rule } from "../types/guardian";

const LEGACY_CUSTOM_RULES_KEY = "clipboard-guardian:custom-rules:v1";
const LEGACY_AGREEMENT_KEY = "clipboard-guardian:agreement-version";

export const AGREEMENT_VERSION = "2026-07-12-v1";

export interface LocalDataSnapshot {
  agreement_version: string | null;
  custom_rules: Rule[];
  storage_path: string;
}

let browserData: LocalDataSnapshot = {
  agreement_version: null,
  custom_rules: [],
  storage_path: "浏览器预览模式：仅保存在当前页面内存中"
};

export async function loadLocalData(): Promise<LocalDataSnapshot> {
  clearLegacyLocalStorage();
  if (runningInTauri()) {
    const data = await invoke<LocalDataSnapshot>("load_local_data");
    return { ...data, custom_rules: data.custom_rules.filter(isStoredRule) };
  }
  return cloneSnapshot(browserData);
}

export async function loadCustomRules(): Promise<Rule[]> {
  return (await loadLocalData()).custom_rules;
}

export async function saveCustomRules(rules: Rule[]): Promise<void> {
  const validRules = rules.filter(isStoredRule);
  if (validRules.length !== rules.length) throw new Error("存在无法保存的自定义规则");

  if (runningInTauri()) {
    await invoke("save_custom_rules", { rules: validRules });
    return;
  }
  browserData = { ...browserData, custom_rules: structuredClone(validRules) };
}

export async function acceptAgreement(): Promise<void> {
  await setAgreementVersion(AGREEMENT_VERSION);
}

export async function withdrawAgreement(): Promise<void> {
  await setAgreementVersion(null);
}

async function setAgreementVersion(version: string | null): Promise<void> {
  if (runningInTauri()) {
    await invoke("set_agreement_version", { version });
    return;
  }
  browserData = { ...browserData, agreement_version: version };
}

function runningInTauri() {
  return typeof window !== "undefined" && typeof window.__TAURI_INTERNALS__ !== "undefined";
}

function clearLegacyLocalStorage() {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.removeItem(LEGACY_CUSTOM_RULES_KEY);
    window.localStorage.removeItem(LEGACY_AGREEMENT_KEY);
  } catch {
    // localStorage 可能被浏览器策略禁用；新的存储流程不依赖它。
  }
}

function cloneSnapshot(snapshot: LocalDataSnapshot): LocalDataSnapshot {
  return {
    ...snapshot,
    custom_rules: structuredClone(snapshot.custom_rules)
  };
}

function isStoredRule(value: unknown): value is Rule {
  if (!value || typeof value !== "object") return false;
  const rule = value as Partial<Rule>;
  const matcherType = rule.matcher && "type" in rule.matcher ? rule.matcher.type : undefined;
  const actionType = rule.action && "type" in rule.action ? rule.action.type : undefined;
  return (
    typeof rule.id === "string" &&
    rule.id.startsWith("custom.") &&
    typeof rule.name === "string" &&
    typeof rule.enabled === "boolean" &&
    typeof rule.priority === "number" &&
    typeof rule.matcher === "object" &&
    rule.matcher !== null &&
    ["exact", "contains", "regex"].includes(String(matcherType)) &&
    typeof rule.conditions === "object" &&
    rule.conditions !== null &&
    typeof rule.action === "object" &&
    rule.action !== null &&
    [
      "allow",
      "notify",
      "ask_user",
      "mask",
      "replace",
      "clear_after",
      "clear_immediately"
    ].includes(String(actionType)) &&
    ["low", "medium", "high", "critical"].includes(String(rule.risk_level))
  );
}
