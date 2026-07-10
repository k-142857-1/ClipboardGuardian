import { StatusBadge } from "../components/StatusBadge";

const events = [
  {
    time: "2026-07-10 09:20",
    ruleId: "builtin.database_url",
    risk: "严重风险",
    action: "延时清除"
  },
  {
    time: "2026-07-10 09:04",
    ruleId: "builtin.email",
    risk: "中风险",
    action: "提醒"
  }
];

export default function History() {
  return (
    <div className="page-stack">
      <header className="page-header">
        <div>
          <p className="eyebrow">History</p>
          <h2>事件元数据</h2>
        </div>
        <StatusBadge tone="neutral">不保存原文</StatusBadge>
      </header>

      <section className="panel">
        <div className="history-list">
          {events.map((event) => (
            <div className="history-row" key={`${event.time}-${event.ruleId}`}>
              <span>{event.time}</span>
              <strong>{event.ruleId}</strong>
              <span>{event.risk}</span>
              <span>{event.action}</span>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
