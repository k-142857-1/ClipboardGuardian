import { useEffect, useState } from "react";
import { StatusBadge } from "../components/StatusBadge";
import { getDefaultRules, validateRule } from "../services/guardian-api";
import { loadCustomRules, saveCustomRules } from "../services/local-data";
import type {
  ProtectionAction,
  RiskLevel,
  Rule,
  RuleMatcher,
  RuleValidationResponse
} from "../types/guardian";

type EditableMatcherType = Exclude<RuleMatcher["type"], "builtin">;
type ActionType = ProtectionAction["type"];

export default function Rules() {
  const [defaultRules, setDefaultRules] = useState<Rule[]>([]);
  const [customRules, setCustomRules] = useState<Rule[]>([]);
  const [editingRule, setEditingRule] = useState<Rule | null>(null);
  const [issues, setIssues] = useState<RuleValidationResponse["issues"]>([]);
  const [saving, setSaving] = useState(false);
  const [storageError, setStorageError] = useState<string | null>(null);

  useEffect(() => {
    Promise.all([getDefaultRules(), loadCustomRules()])
      .then(([defaults, custom]) => {
        setDefaultRules(defaults);
        setCustomRules(custom);
        setStorageError(null);
      })
      .catch((error) => {
        setDefaultRules([]);
        setCustomRules([]);
        setStorageError(error instanceof Error ? error.message : String(error));
      });
  }, []);

  async function persist(rules: Rule[]) {
    await saveCustomRules(rules);
    setCustomRules(rules);
    setStorageError(null);
  }

  function startCreate() {
    setIssues([]);
    setEditingRule(createRule());
  }

  function startEdit(rule: Rule) {
    setIssues([]);
    setEditingRule(structuredClone(rule));
  }

  async function handleSave(event: React.FormEvent) {
    event.preventDefault();
    if (!editingRule) return;

    setSaving(true);
    try {
      const result = await validateRule(editingRule);
      if (!result.valid) {
        setIssues(result.issues);
        return;
      }

      const exists = customRules.some((rule) => rule.id === editingRule.id);
      await persist(
        exists
          ? customRules.map((rule) => (rule.id === editingRule.id ? editingRule : rule))
          : [...customRules, editingRule]
      );
      setEditingRule(null);
      setIssues([]);
    } catch (error) {
      setStorageError(error instanceof Error ? error.message : String(error));
    } finally {
      setSaving(false);
    }
  }

  async function toggleRule(rule: Rule) {
    try {
      await persist(
        customRules.map((item) =>
          item.id === rule.id ? { ...item, enabled: !item.enabled } : item
        )
      );
    } catch (error) {
      setStorageError(error instanceof Error ? error.message : String(error));
    }
  }

  async function deleteRule(rule: Rule) {
    if (!window.confirm(`确定删除自定义规则“${rule.name}”吗？`)) return;
    try {
      await persist(customRules.filter((item) => item.id !== rule.id));
      if (editingRule?.id === rule.id) setEditingRule(null);
    } catch (error) {
      setStorageError(error instanceof Error ? error.message : String(error));
    }
  }

  return (
    <div className="page-stack">
      <header className="page-header">
        <div>
          <p className="eyebrow">Rules</p>
          <h2>保护规则</h2>
        </div>
        <button type="button" className="primary-button" onClick={startCreate}>
          添加自定义规则
        </button>
      </header>

      {storageError && <div className="validation-summary" role="alert">{storageError}</div>}

      {editingRule && (
        <RuleEditor
          rule={editingRule}
          issues={issues}
          saving={saving}
          onChange={setEditingRule}
          onCancel={() => {
            setEditingRule(null);
            setIssues([]);
          }}
          onSave={handleSave}
        />
      )}

      <section className="panel table-panel">
        <div className="section-heading compact-heading">
          <div>
            <h3>自定义规则</h3>
            <p>保存在用户下载目录的 JSON 文件中，扫描时由 Rust 规则引擎再次校验。</p>
          </div>
          <StatusBadge tone={customRules.length > 0 ? "safe" : "neutral"}>
            {customRules.length} 条
          </StatusBadge>
        </div>

        {customRules.length === 0 ? (
          <p className="empty-state rule-empty-state">
            尚未创建自定义规则。请勿把真实密码、私钥或账号直接写入规则内容。
          </p>
        ) : (
          <div className="rule-table rule-table--editable">
            <div className="rule-table__head">
              <span>规则</span>
              <span>状态</span>
              <span>优先级</span>
              <span>动作</span>
              <span>操作</span>
            </div>
            {customRules.map((rule) => (
              <div className="rule-row" key={rule.id}>
                <div>
                  <strong>{rule.name}</strong>
                  <p>{matcherText(rule.matcher)}</p>
                </div>
                <button type="button" className="status-button" onClick={() => toggleRule(rule)}>
                  <StatusBadge tone={rule.enabled ? "safe" : "neutral"}>
                    {rule.enabled ? "启用" : "停用"}
                  </StatusBadge>
                </button>
                <span>{rule.priority}</span>
                <span>{actionText(rule.action.type)}</span>
                <div className="row-actions">
                  <button type="button" className="secondary-button small-button" onClick={() => startEdit(rule)}>
                    编辑
                  </button>
                  <button type="button" className="danger-button small-button" onClick={() => deleteRule(rule)}>
                    删除
                  </button>
                </div>
              </div>
            ))}
          </div>
        )}
      </section>

      <section className="panel table-panel">
        <div className="section-heading compact-heading">
          <div>
            <h3>内置默认规则</h3>
            <p>由应用提供，只读展示。</p>
          </div>
          <StatusBadge tone="neutral">{defaultRules.length} 条</StatusBadge>
        </div>
        <div className="rule-table">
          <div className="rule-table__head">
            <span>规则</span>
            <span>状态</span>
            <span>优先级</span>
            <span>动作</span>
          </div>
          {defaultRules.map((rule) => (
            <div className="rule-row" key={rule.id}>
              <div>
                <strong>{rule.name}</strong>
                <p>{rule.description ?? rule.id}</p>
              </div>
              <StatusBadge tone={rule.enabled ? "safe" : "neutral"}>
                {rule.enabled ? "启用" : "停用"}
              </StatusBadge>
              <span>{rule.priority}</span>
              <span>{actionText(rule.action.type)}</span>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}

interface RuleEditorProps {
  rule: Rule;
  issues: RuleValidationResponse["issues"];
  saving: boolean;
  onChange: (rule: Rule) => void;
  onCancel: () => void;
  onSave: (event: React.FormEvent) => void;
}

function RuleEditor({ rule, issues, saving, onChange, onCancel, onSave }: RuleEditorProps) {
  const matcherType = rule.matcher.type as EditableMatcherType;
  const matcherValue =
    rule.matcher.type === "regex"
      ? rule.matcher.pattern
      : rule.matcher.type === "builtin"
        ? rule.matcher.name
        : rule.matcher.value;

  return (
    <form className="panel rule-editor" onSubmit={onSave}>
      <div className="section-heading">
        <div>
          <p className="eyebrow">CUSTOM RULE</p>
          <h3>{rule.name || "新建自定义规则"}</h3>
        </div>
        <span className="rule-id">{rule.id}</span>
      </div>

      {issues.length > 0 && (
        <div className="validation-summary" role="alert">
          <strong>请修正规则：</strong>
          <ul>
            {issues.map((issue, index) => (
              <li key={issue.field + index}>{issue.message}</li>
            ))}
          </ul>
        </div>
      )}

      <div className="form-grid">
        <label className="field">
          <span>规则名称</span>
          <input
            required
            value={rule.name}
            onChange={(event) => onChange({ ...rule, name: event.target.value })}
          />
        </label>

        <label className="field">
          <span>风险等级</span>
          <select
            value={rule.risk_level}
            onChange={(event) =>
              onChange({ ...rule, risk_level: event.target.value as RiskLevel })
            }
          >
            <option value="low">低</option>
            <option value="medium">中</option>
            <option value="high">高</option>
            <option value="critical">严重</option>
          </select>
        </label>

        <label className="field field--wide">
          <span>说明</span>
          <textarea
            value={rule.description ?? ""}
            onChange={(event) => onChange({ ...rule, description: event.target.value || null })}
          />
        </label>

        <label className="field">
          <span>匹配方式</span>
          <select
            value={matcherType}
            onChange={(event) =>
              onChange({
                ...rule,
                matcher: createMatcher(event.target.value as EditableMatcherType)
              })
            }
          >
            <option value="contains">包含文本</option>
            <option value="exact">完全匹配</option>
            <option value="regex">正则表达式</option>
          </select>
        </label>

        <label className="field">
          <span>{matcherType === "regex" ? "正则表达式" : "匹配内容"}</span>
          <input
            required
            value={matcherValue}
            placeholder={matcherType === "regex" ? "demo-[0-9]{4}" : "虚构匹配文本"}
            onChange={(event) =>
              onChange({ ...rule, matcher: updateMatcherValue(rule.matcher, event.target.value) })
            }
          />
        </label>

        <label className="field">
          <span>优先级</span>
          <input
            type="number"
            min={-1000}
            max={1000}
            value={rule.priority}
            onChange={(event) => onChange({ ...rule, priority: Number(event.target.value) })}
          />
        </label>

        <label className="field">
          <span>最大扫描字符数</span>
          <input
            type="number"
            min={1}
            max={65536}
            value={rule.conditions.max_length ?? 16384}
            onChange={(event) =>
              onChange({
                ...rule,
                conditions: { ...rule.conditions, max_length: Number(event.target.value) }
              })
            }
          />
        </label>

        <label className="field">
          <span>保护动作</span>
          <select
            value={rule.action.type}
            onChange={(event) =>
              onChange({ ...rule, action: createAction(event.target.value as ActionType) })
            }
          >
            <option value="notify">提醒</option>
            <option value="ask_user">询问用户</option>
            <option value="mask">脱敏</option>
            <option value="replace">替换</option>
            <option value="clear_after">延时清除</option>
            <option value="clear_immediately">立即清除</option>
            <option value="allow">允许</option>
          </select>
        </label>

        <ActionFields rule={rule} onChange={onChange} />

        <label className="check-field">
          <input
            type="checkbox"
            checked={rule.conditions.case_sensitive}
            onChange={(event) =>
              onChange({
                ...rule,
                conditions: { ...rule.conditions, case_sensitive: event.target.checked }
              })
            }
          />
          区分大小写
        </label>

        <label className="check-field">
          <input
            type="checkbox"
            checked={rule.enabled}
            onChange={(event) => onChange({ ...rule, enabled: event.target.checked })}
          />
          创建后立即启用
        </label>
      </div>

      <div className="editor-actions">
        <button type="button" className="secondary-button" onClick={onCancel}>
          取消
        </button>
        <button type="submit" className="primary-button" disabled={saving}>
          {saving ? "验证中" : "保存规则"}
        </button>
      </div>
    </form>
  );
}

function ActionFields({ rule, onChange }: { rule: Rule; onChange: (rule: Rule) => void }) {
  if (rule.action.type === "mask") {
    const action = rule.action;
    return (
      <>
        <label className="field">
          <span>保留开头字符</span>
          <input
            type="number"
            min={0}
            value={action.preserve_start}
            onChange={(event) =>
              onChange({
                ...rule,
                action: { ...action, preserve_start: Number(event.target.value) }
              })
            }
          />
        </label>
        <label className="field">
          <span>保留结尾字符</span>
          <input
            type="number"
            min={0}
            value={action.preserve_end}
            onChange={(event) =>
              onChange({
                ...rule,
                action: { ...action, preserve_end: Number(event.target.value) }
              })
            }
          />
        </label>
        <label className="field">
          <span>替代符号</span>
          <input
            value={action.replacement}
            onChange={(event) =>
              onChange({ ...rule, action: { ...action, replacement: event.target.value } })
            }
          />
        </label>
      </>
    );
  }

  if (rule.action.type === "replace") {
    const action = rule.action;
    return (
      <label className="field">
        <span>替换文本</span>
        <input
          value={action.replacement}
          onChange={(event) =>
            onChange({ ...rule, action: { ...action, replacement: event.target.value } })
          }
        />
      </label>
    );
  }

  if (rule.action.type === "clear_after") {
    const action = rule.action;
    return (
      <label className="field">
        <span>延时秒数</span>
        <input
          type="number"
          min={1}
          max={86400}
          value={action.seconds}
          onChange={(event) =>
            onChange({ ...rule, action: { ...action, seconds: Number(event.target.value) } })
          }
        />
      </label>
    );
  }

  return null;
}

function createRule(): Rule {
  const unique = typeof crypto.randomUUID === "function" ? crypto.randomUUID() : String(Date.now());
  return {
    id: "custom." + unique,
    name: "",
    description: null,
    enabled: true,
    priority: 50,
    matcher: { type: "contains", value: "" },
    conditions: {
      content_types: ["text"],
      max_length: 16384,
      case_sensitive: false
    },
    action: { type: "notify" },
    risk_level: "medium"
  };
}

function createMatcher(type: EditableMatcherType): RuleMatcher {
  return type === "regex" ? { type, pattern: "" } : { type, value: "" };
}

function updateMatcherValue(matcher: RuleMatcher, value: string): RuleMatcher {
  switch (matcher.type) {
    case "regex":
      return { ...matcher, pattern: value };
    case "exact":
    case "contains":
      return { ...matcher, value };
    case "builtin":
      return matcher;
  }
}

function createAction(type: ActionType): ProtectionAction {
  switch (type) {
    case "mask":
      return { type, preserve_start: 2, preserve_end: 2, replacement: "****" };
    case "replace":
      return { type, replacement: "[已替换]" };
    case "clear_after":
      return { type, seconds: 30 };
    case "allow":
    case "notify":
    case "ask_user":
    case "clear_immediately":
      return { type };
  }
}

function matcherText(matcher: RuleMatcher) {
  switch (matcher.type) {
    case "exact":
      return "完全匹配：" + matcher.value;
    case "contains":
      return "包含：" + matcher.value;
    case "regex":
      return "正则：" + matcher.pattern;
    case "builtin":
      return "内置：" + matcher.name;
  }
}

function actionText(action: string) {
  const map: Record<string, string> = {
    allow: "允许",
    notify: "提醒",
    ask_user: "询问用户",
    mask: "脱敏",
    replace: "替换",
    clear_after: "延时清除",
    clear_immediately: "立即清除"
  };
  return map[action] ?? action;
}
