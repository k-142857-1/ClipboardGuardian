import { useState } from "react";
import Dashboard from "./pages/Dashboard";
import History from "./pages/History";
import Rules from "./pages/Rules";
import Settings from "./pages/Settings";

type Page = "dashboard" | "rules" | "history" | "settings";

const pages: Array<{ id: Page; label: string }> = [
  { id: "dashboard", label: "概览" },
  { id: "rules", label: "规则" },
  { id: "history", label: "历史" },
  { id: "settings", label: "设置" }
];

export default function App() {
  const [activePage, setActivePage] = useState<Page>("dashboard");

  return (
    <main className="app-shell">
      <aside className="sidebar" aria-label="主导航">
        <div className="brand-block">
          <div className="brand-mark">CG</div>
          <div>
            <h1>Clipboard Guardian</h1>
            <p>本地剪贴板保护原型</p>
          </div>
        </div>
        <nav className="nav-tabs">
          {pages.map((page) => (
            <button
              key={page.id}
              type="button"
              className={activePage === page.id ? "active" : ""}
              onClick={() => setActivePage(page.id)}
            >
              {page.label}
            </button>
          ))}
        </nav>
      </aside>

      <section className="content-shell">
        {activePage === "dashboard" && <Dashboard />}
        {activePage === "rules" && <Rules />}
        {activePage === "history" && <History />}
        {activePage === "settings" && <Settings />}
      </section>
    </main>
  );
}
