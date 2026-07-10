import { useEffect, useState } from "react";
import { StatusBadge } from "../components/StatusBadge";
import { getDefaultRules } from "../services/guardian-api";
import type { Rule } from "../types/guardian";

export default function Rules() {
  const [rules, setRules] = useState<Rule[]>([]);

  useEffect(() => {
    getDefaultRules().then(setRules).catch(() => setRules([]));
  }, []);

  return (
    <div className="page-stack">
      <header className="page-header">
        <div>
          <p className="eyebrow">Rules</p>
          <h2>默认规则</h2>
        </div>
        <button type="button" className="secondary-button" disabled>
          添加自定义规则
        </button>
      </header>

      <section className="panel table-panel">
        <div className="rule-table">
          <div className="rule-table__head">
            <span>规则</span>
            <span>状态</span>
            <span>优先级</span>
            <span>动作</span>
          </div>
          {rules.map((rule) => (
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
