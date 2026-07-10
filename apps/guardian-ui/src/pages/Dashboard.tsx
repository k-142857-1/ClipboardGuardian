import { useEffect, useState } from "react";
import { StatusBadge } from "../components/StatusBadge";
import { getPlatformCapabilities, scanText } from "../services/guardian-api";
import type { PlatformCapabilities, ProtectionDecision } from "../types/guardian";

const sampleText = "postgres://demo_user:demo_pass@localhost:5432/demo_db";

export default function Dashboard() {
  const [text, setText] = useState(sampleText);
  const [decision, setDecision] = useState<ProtectionDecision | null>(null);
  const [capabilities, setCapabilities] = useState<PlatformCapabilities | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    getPlatformCapabilities().then(setCapabilities).catch(() => {
      setCapabilities({
        platform: "unknown",
        can_read_text: false,
        can_write_text: false,
        can_clear: false,
        can_listen_background: false,
        can_notify: false,
        supports_sensitive_clipboard_flag: false,
        limitations: ["无法读取平台能力。"]
      });
    });
  }, []);

  async function handleScan() {
    setBusy(true);
    try {
      setDecision(await scanText(text));
    } finally {
      setBusy(false);
    }
  }

  const tone = decision?.risk_level === "critical" || decision?.risk_level === "high"
    ? "danger"
    : decision?.risk_level === "medium"
      ? "warn"
      : "safe";

  return (
    <div className="page-stack">
      <header className="page-header">
        <div>
          <p className="eyebrow">Dashboard</p>
          <h2>保护状态</h2>
        </div>
        <StatusBadge tone="safe">本地处理</StatusBadge>
      </header>

      <section className="summary-grid">
        <div className="panel">
          <p className="label">当前状态</p>
          <strong>保护原型已启用</strong>
          <span>第一阶段不会访问真实系统剪贴板。</span>
        </div>
        <div className="panel">
          <p className="label">平台能力</p>
          <strong>{capabilities?.platform ?? "检测中"}</strong>
          <span>{capabilities?.can_listen_background ? "支持后台监听" : "后台监听未声明支持"}</span>
        </div>
        <div className="panel">
          <p className="label">隐私策略</p>
          <strong>不保存原文</strong>
          <span>历史记录只允许保存事件元数据。</span>
        </div>
      </section>

      <section className="panel scan-panel">
        <div className="section-heading">
          <div>
            <h3>本地扫描测试</h3>
            <p>内容仅在本地处理，用于开发调试。</p>
          </div>
          <button type="button" className="primary-button" onClick={handleScan} disabled={busy}>
            {busy ? "扫描中" : "扫描文本"}
          </button>
        </div>
        <textarea
          value={text}
          onChange={(event) => setText(event.target.value)}
          aria-label="测试文本"
          spellCheck={false}
        />
      </section>

      <section className="panel">
        <div className="section-heading">
          <div>
            <h3>扫描结果</h3>
            <p>{decision?.reason ?? "尚未扫描"}</p>
          </div>
          {decision && <StatusBadge tone={tone}>{riskText(decision.risk_level)}</StatusBadge>}
        </div>
        {decision ? (
          <div className="result-grid">
            <div>
              <p className="label">建议动作</p>
              <strong>{actionText(decision.action.type)}</strong>
            </div>
            <div>
              <p className="label">安全预览</p>
              <strong>{decision.safe_preview ?? "无敏感预览"}</strong>
            </div>
            <div>
              <p className="label">命中规则</p>
              <strong>{decision.matched_rules.length}</strong>
            </div>
          </div>
        ) : (
          <p className="empty-state">输入虚构测试文本后执行扫描。</p>
        )}
        {decision && decision.matched_rules.length > 0 && (
          <ul className="rule-hit-list">
            {decision.matched_rules.map((rule) => (
              <li key={rule.rule_id}>
                <span>{rule.rule_name}</span>
                <StatusBadge tone={rule.risk_level === "critical" || rule.risk_level === "high" ? "danger" : "warn"}>
                  {riskText(rule.risk_level)}
                </StatusBadge>
              </li>
            ))}
          </ul>
        )}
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

function riskText(risk: string) {
  const map: Record<string, string> = {
    none: "无风险",
    low: "低风险",
    medium: "中风险",
    high: "高风险",
    critical: "严重风险"
  };
  return map[risk] ?? risk;
}
