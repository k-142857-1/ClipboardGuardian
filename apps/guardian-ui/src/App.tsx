import { useEffect, useState } from "react";
import { UserAgreement } from "./components/UserAgreement";
import Dashboard from "./pages/Dashboard";
import History from "./pages/History";
import Rules from "./pages/Rules";
import Settings from "./pages/Settings";
import {
  acceptAgreement,
  AGREEMENT_VERSION,
  loadLocalData,
  withdrawAgreement
} from "./services/local-data";

type Page = "dashboard" | "rules" | "history" | "settings";

const pages: Array<{ id: Page; label: string }> = [
  { id: "dashboard", label: "概览" },
  { id: "rules", label: "规则" },
  { id: "history", label: "历史" },
  { id: "settings", label: "设置" }
];

export default function App() {
  const [activePage, setActivePage] = useState<Page>("dashboard");
  const [agreementAccepted, setAgreementAccepted] = useState<boolean | null>(null);
  const [agreementVisible, setAgreementVisible] = useState(false);
  const [declined, setDeclined] = useState(false);
  const [storageError, setStorageError] = useState<string | null>(null);

  useEffect(() => {
    void initializeLocalData();
  }, []);

  async function initializeLocalData() {
    setStorageError(null);
    try {
      const data = await loadLocalData();
      setAgreementAccepted(data.agreement_version === AGREEMENT_VERSION);
    } catch (error) {
      setStorageError(errorMessage(error));
    }
  }

  async function handleAcceptAgreement() {
    try {
      await acceptAgreement();
      setAgreementAccepted(true);
      setAgreementVisible(false);
      setDeclined(false);
      setStorageError(null);
    } catch (error) {
      setStorageError(errorMessage(error));
    }
  }

  async function handleWithdrawAgreement() {
    try {
      await withdrawAgreement();
      setAgreementAccepted(false);
      setAgreementVisible(false);
      setDeclined(true);
      setStorageError(null);
    } catch (error) {
      setStorageError(errorMessage(error));
    }
  }

  if (agreementAccepted === null) {
    return (
      <main className="agreement-gate">
        <section className="panel agreement-declined">
          <div className="brand-mark">CG</div>
          <h1>{storageError ? "无法读取本地配置" : "正在读取本地配置"}</h1>
          <p>{storageError ?? "请稍候……"}</p>
          {storageError && (
            <button type="button" className="primary-button" onClick={initializeLocalData}>
              重试
            </button>
          )}
        </section>
      </main>
    );
  }

  if (!agreementAccepted) {
    if (declined) {
      return (
        <main className="agreement-gate">
          <section className="panel agreement-declined">
            <div className="brand-mark">CG</div>
            <h1>程序尚未启用</h1>
            <p>你尚未同意用户协议，Clipboard Guardian 不会处理任何测试内容。</p>
            <button type="button" className="primary-button" onClick={() => setDeclined(false)}>
              重新查看协议
            </button>
          </section>
        </main>
      );
    }

    return (
      <>
        <UserAgreement
          required
          onAccept={handleAcceptAgreement}
          onDecline={() => setDeclined(true)}
        />
        {storageError && <div className="toast-error" role="alert">{storageError}</div>}
      </>
    );
  }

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
        <button type="button" className="sidebar-link" onClick={() => setAgreementVisible(true)}>
          用户协议与隐私
        </button>
      </aside>

      <section className="content-shell">
        {activePage === "dashboard" && <Dashboard />}
        {activePage === "rules" && <Rules />}
        {activePage === "history" && <History />}
        {activePage === "settings" && <Settings />}
      </section>
      {agreementVisible && (
        <UserAgreement
          required={false}
          onAccept={handleAcceptAgreement}
          onClose={() => setAgreementVisible(false)}
          onWithdraw={handleWithdrawAgreement}
        />
      )}
      {storageError && <div className="toast-error" role="alert">{storageError}</div>}
    </main>
  );
}

function errorMessage(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}
