import { useEffect, useState } from "react";
import { StatusBadge } from "../components/StatusBadge";
import { getPlatformCapabilities } from "../services/guardian-api";
import type { PlatformCapabilities } from "../types/guardian";

export default function Settings() {
  const [enabled, setEnabled] = useState(true);
  const [clearSeconds, setClearSeconds] = useState(30);
  const [historyEnabled, setHistoryEnabled] = useState(false);
  const [capabilities, setCapabilities] = useState<PlatformCapabilities | null>(null);

  useEffect(() => {
    getPlatformCapabilities().then(setCapabilities).catch(() => setCapabilities(null));
  }, []);

  return (
    <div className="page-stack">
      <header className="page-header">
        <div>
          <p className="eyebrow">Settings</p>
          <h2>保护设置</h2>
        </div>
        <StatusBadge tone={enabled ? "safe" : "neutral"}>{enabled ? "已启用" : "已停用"}</StatusBadge>
      </header>

      <section className="settings-grid">
        <label className="setting-row panel">
          <span>
            <strong>启用保护</strong>
            <small>关闭后只保留本地测试界面。</small>
          </span>
          <input type="checkbox" checked={enabled} onChange={(event) => setEnabled(event.target.checked)} />
        </label>

        <label className="setting-row panel">
          <span>
            <strong>默认清除时间</strong>
            <small>仅用于未来真实剪贴板适配。</small>
          </span>
          <input
            type="number"
            min={5}
            max={600}
            value={clearSeconds}
            onChange={(event) => setClearSeconds(Number(event.target.value))}
          />
        </label>

        <label className="setting-row panel">
          <span>
            <strong>本地事件记录</strong>
            <small>只保存时间、规则 ID、风险等级和动作。</small>
          </span>
          <input
            type="checkbox"
            checked={historyEnabled}
            onChange={(event) => setHistoryEnabled(event.target.checked)}
          />
        </label>
      </section>

      <section className="panel">
        <div className="section-heading">
          <div>
            <h3>平台能力说明</h3>
            <p>{capabilities?.platform ?? "尚未检测"}</p>
          </div>
        </div>
        <ul className="capability-list">
          {(capabilities?.limitations ?? ["当前无法读取平台能力。"]).map((item) => (
            <li key={item}>{item}</li>
          ))}
        </ul>
      </section>
    </div>
  );
}
