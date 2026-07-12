import { useState } from "react";
import { AGREEMENT_VERSION } from "../services/local-data";

interface UserAgreementProps {
  required: boolean;
  onAccept: () => void | Promise<void>;
  onClose?: () => void;
  onDecline?: () => void;
  onWithdraw?: () => void | Promise<void>;
}

export function UserAgreement({
  required,
  onAccept,
  onClose,
  onDecline,
  onWithdraw
}: UserAgreementProps) {
  const [confirmed, setConfirmed] = useState(false);

  return (
    <div className="agreement-backdrop" role="presentation">
      <section
        className="agreement-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="agreement-title"
        aria-describedby="agreement-summary"
      >
        <header>
          <p className="eyebrow">USER AGREEMENT · {AGREEMENT_VERSION}</p>
          <h2 id="agreement-title">用户协议与隐私说明</h2>
          <p id="agreement-summary">
            请在使用 Clipboard Guardian 前阅读本协议。首次使用必须明确同意后才能进入程序。
          </p>
        </header>

        <div className="agreement-content" tabIndex={0}>
          <h3>1. 本地处理与隐私承诺</h3>
          <ul>
            <li>被扫描的剪贴板原文只在当前设备内存中用于规则判断。</li>
            <li>程序不会把剪贴板原文保存到本地文件、历史记录、日志或数据库。</li>
            <li>程序不会上传剪贴板原文，也不包含统计 SDK、广告 SDK 或内容分析服务。</li>
            <li>扫描结果只返回规则 ID、风险等级、建议动作和经过隐藏处理的安全预览。</li>
          </ul>

          <h3>2. 会保存在本机的数据</h3>
          <ul>
            <li>协议版本号，用于判断是否需要再次展示本协议。</li>
            <li>用户主动创建的自定义规则配置，包括规则名称和匹配表达式。</li>
            <li>
              这些配置以明文 JSON 保存在“下载/Clipboard Guardian/guardian-data.json”，不会上传；
              请勿直接把真实密码或私钥写入规则。
            </li>
          </ul>

          <h3>3. 当前能力限制</h3>
          <p>
            当前版本仍处于原型阶段。部分平台的系统剪贴板监听、通知、延时清除和移动端能力尚未完成，
            程序会按实际能力降级，不会绕过操作系统隐私限制。
          </p>

          <h3>4. 用户选择</h3>
          <p>
            你可以拒绝本协议并停止使用，也可以稍后从程序侧栏重新查看或撤回同意。撤回后程序将再次锁定，
            直到你重新阅读并同意当前版本协议。删除上述 JSON 文件会同时清除协议状态和自定义规则。
          </p>
        </div>

        {required ? (
          <label className="agreement-confirmation">
            <input
              type="checkbox"
              checked={confirmed}
              onChange={(event) => setConfirmed(event.target.checked)}
            />
            <span>我已阅读并同意上述用户协议与隐私说明</span>
          </label>
        ) : null}

        <footer className="agreement-actions">
          {required ? (
            <button type="button" className="text-button" onClick={onDecline}>
              暂不同意
            </button>
          ) : (
            <>
              <button type="button" className="danger-button" onClick={onWithdraw}>
                撤回同意
              </button>
              <button type="button" className="secondary-button" onClick={onClose}>
                关闭
              </button>
            </>
          )}
          {required && (
            <button
              type="button"
              className="primary-button"
              disabled={!confirmed}
              onClick={onAccept}
            >
              同意并进入程序
            </button>
          )}
        </footer>
      </section>
    </div>
  );
}
