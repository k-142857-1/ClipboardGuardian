# Clipboard Guardian

Clipboard Guardian 是一个跨平台剪贴板安全保护器原型。当前阶段的目标是把 Rust 核心规则引擎、默认规则、平台抽象、Tauri 2 命令和 React 管理界面搭起来，优先保证可测试、易扩展和隐私边界清晰。

第一版全部在本地处理，不上传剪贴板内容，不接入统计 SDK，不保存原始剪贴板内容。历史记录设计只允许保存事件元数据。

## 当前完成度

已完成：

- Rust workspace 与分层 crate：核心规则、默认规则、平台抽象、存储占位。
- `ClipboardItem`、`ProtectionAction`、`Rule`、`RuleMatcher`、`PlatformCapabilities` 等核心模型。
- 文本标准化、长度限制、规则遍历、匹配计算、动作冲突解决和安全预览。
- 默认规则：银行卡 Luhn 候选、JWT、PEM 私钥、API Key 前缀、数据库 URL、IPv4、邮箱。
- JSON 自定义规则加载与验证入口。
- `MockClipboardAdapter` 和桌面平台适配器骨架。
- Tauri 命令：`scan_text`、`get_default_rules`、`validate_rule`、`get_platform_capabilities`。
- React + TypeScript 中文界面：概览、规则、历史、设置。
- Android Kotlin 与 iOS Swift 移动端占位骨架。

尚未完成：

- 真实 Windows、macOS、Linux 系统剪贴板读写和监听。
- 系统托盘、系统通知、延时清除调度器。
- Android/iOS 原生插件与 Rust 核心的实际桥接。
- 安全配置持久化、导入导出和完整历史数据库。
- 生产级安装包图标、签名和发布流程。

## 架构说明

核心原则是把规则引擎与平台 API 隔离：

- `guardian-core` 不读取、不写入系统剪贴板，只处理输入模型并返回决策。
- `guardian-rules` 提供默认规则、内置匹配器和自定义规则验证。
- `guardian-platform` 只定义剪贴板适配与能力模型，第一阶段仅提供 Mock 和明确的 Unsupported 骨架。
- `guardian-storage` 只保留配置和事件元数据模型，不保存剪贴板原文。
- `apps/guardian-ui` 通过 Tauri 命令访问 Rust 能力，React 组件只调用 `guardian-api.ts`。

动作严格程度集中定义在 `crates/guardian-core/src/decision.rs`：

```text
Allow < Notify < AskUser < Mask < Replace < ClearAfter < ClearImmediately
```

## 文件结构

```text
.
├── Cargo.toml
├── package.json
├── apps/guardian-ui/
│   ├── src/
│   └── src-tauri/
├── crates/
│   ├── guardian-core/
│   ├── guardian-rules/
│   ├── guardian-platform/
│   └── guardian-storage/
├── plugins/clipboard-guardian/
├── schemas/
└── tests/
```

## 环境要求

- Node.js 24 或兼容版本。
- npm 11 或兼容版本。
- Rust stable 与 Cargo。
- Tauri 2 构建所需的系统依赖。
- 目标平台原生工具链：Windows WebView2、macOS Xcode tools、Linux WebKitGTK，移动端还需要 Android Studio 或 Xcode。

## 安装依赖

```bash
npm install
```

Rust 依赖由 Cargo 在首次检查或构建时解析：

```bash
cargo check --workspace
```

## 开发运行

前端浏览器预览：

```bash
npm run dev
```

Tauri 桌面开发：

```bash
npm --workspace apps/guardian-ui run tauri dev
```

当前真实剪贴板适配尚未实现，浏览器预览和 Tauri 界面主要用于调试规则扫描流程。

## Rust 测试

```bash
cargo fmt --check
cargo check --workspace
cargo test --workspace
```

测试覆盖文本标准化、精确匹配、包含匹配、正则匹配、无效正则容错、Luhn、JWT、冲突优先级、禁用规则、空文本、超长文本、JSON 规则反序列化、Mock 剪贴板和安全预览不泄露原文。

## 前端构建

```bash
npm run typecheck
npm run build
```

前端在非 Tauri 环境下使用本地 fallback 数据，不访问系统剪贴板。

## Tauri 构建

```bash
npm --workspace apps/guardian-ui run tauri build
```

如果当前环境缺少 Rust、Cargo、WebView 或原生 GUI 依赖，Tauri 构建会失败；这不代表核心规则代码设计失败。

## 当前平台限制

- Windows、macOS、Linux：只提供适配器骨架，未声明真实后台监听能力。
- Wayland：必须按系统隐私限制降级，不绕过后台剪贴板访问限制。
- Android：不使用无障碍服务绕过剪贴板限制，第一阶段只规划前台扫描、安全复制、分享入口和延时清除。
- iOS/iPadOS：不尝试绕过后台和剪贴板隐私机制，第一阶段只规划用户主动触发的安全粘贴、应用内安全复制和 Share Extension。

## 隐私设计

- 默认不保存原始剪贴板内容。
- 不把敏感内容写入日志、数据库、错误报告或控制台。
- 历史记录只保存时间、规则 ID、风险等级和动作。
- 不使用普通 SHA 哈希冒充安全匿名化。
- 自写剪贴板后的去重与循环防护会在真实平台适配阶段实现。
- 清除前的临时恢复内容只能短暂留在内存中。

## 自定义规则示例

```json
{
  "id": "custom.demo-token",
  "name": "示例 token",
  "enabled": true,
  "priority": 50,
  "matcher": { "type": "regex", "pattern": "\\bdemo-token-[A-Za-z0-9]{8}\\b" },
  "conditions": {
    "content_types": ["text"],
    "max_length": 4096,
    "case_sensitive": true
  },
  "action": { "type": "mask", "preserve_start": 4, "preserve_end": 2, "replacement": "****" },
  "risk_level": "medium"
}
```

正则规则必须声明最大扫描长度。虽然 Rust `regex` crate 避免了传统回溯型正则的许多灾难性回溯问题，项目仍然限制扫描长度，避免单条规则造成过高资源消耗。

## 后续开发路线

### 阶段 1：核心原型

- 数据模型
- 规则引擎
- 默认规则
- JSON 自定义规则
- Mock 平台
- 单元测试

### 阶段 2：Windows MVP

- 系统托盘
- 全局剪贴板事件监听
- 文本扫描
- 通知
- 延时清除
- 临时暂停和放行
- 防止自触发循环

### 阶段 3：桌面扩展

- macOS
- Linux X11
- Wayland 能力检测和降级
- HTML、图片和文件剪贴板类型
- 安全配置存储

### 阶段 4：移动端

- Android 前台扫描、安全复制和分享入口
- iOS 安全粘贴和 Share Extension
- 平台能力驱动的 UI
- 移动端权限与隐私提示

### 阶段 5：高级规则

- AND、OR、NOT 条件组合
- 允许列表
- 来源应用条件，仅在平台允许时启用
- 规则导入导出
- 规则版本迁移
- 本地化
- 性能测试和模糊测试

## 贡献规范

- 不提交真实密钥、真实账号或真实个人信息作为测试数据。
- 新规则必须说明误报风险和默认动作。
- 新平台能力必须先更新 `PlatformCapabilities`，再连接 UI。
- 不把占位接口描述成已支持功能。
- 不添加网络请求、统计 SDK 或无关权限。

_本项目使用**Codex ChatGPT5.5**制作_
