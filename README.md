# Clipboard Guardian

Clipboard Guardian 是一个跨平台剪贴板安全保护器原型。项目使用 Rust 实现与平台无关的规则引擎和保护流程，使用 Tauri 2、React 与 TypeScript 提供统一界面，并为 Windows、macOS、Linux、Android 和 iOS 保留符合系统隐私边界的适配层。

当前版本全部在本地处理输入，不上传剪贴板内容，不接入网络服务或统计 SDK。项目的首要目标是建立可编译、可测试、易扩展的安全边界，而不是宣称已经具备所有平台的后台监听能力。

## 当前完成度

已经实现：

- Rust workspace 和按职责拆分的 `guardian-core`、`guardian-rules`、`guardian-platform`、`guardian-service`、`guardian-storage`。
- 剪贴板项目、风险等级、保护动作、规则、匹配器、平台能力和保护决策等核心模型。
- Unicode NFKC 标准化、空白折叠、最大扫描长度限制和不暴露完整原文的安全预览。
- Exact、Contains、Regex、Builtin 四类匹配器，以及无效正则的逐规则容错。
- 银行卡候选与 Luhn 校验、JWT、PEM 私钥头、API Key 前缀、数据库 URL、IPv4 和邮箱默认规则。
- 按动作严格程度、规则优先级、风险等级和规则 ID 进行确定性冲突处理。
- JSON 自定义规则反序列化、运行时校验和 JSON Schema。
- `MockClipboardAdapter`、当前平台分派适配器和明确返回 `Unsupported` 的桌面适配骨架。
- `ProtectionCoordinator`：统一完成读取、扫描以及立即动作的编排；Mask、Replace、ClearImmediately 可通过任意实现了 `ClipboardAdapter` 的适配器执行。
- Tauri 命令：`scan_text`、`get_default_rules`、`validate_rule`、`get_platform_capabilities`。
- React 中文界面：概览、规则、历史和设置页面；浏览器模式使用明确标记的本地演示数据。
- 自定义规则新增、编辑、启停和删除；规则配置保存在用户下载目录，扫描时由 Rust 再次校验。
- 首次启动用户协议阻断、侧栏重新查看和撤回同意入口。

尚未实现：

- Windows、macOS、Linux 的真实系统剪贴板读写、清除和事件监听。
- 系统托盘、系统通知、用户确认窗口和延时清除调度器。
- `ClearAfter` 的定时执行与“剪贴板已变化则取消清除”保护。
- 程序自身写入剪贴板后的循环触发防护。
- 设置和历史元数据的持久化。
- History 页面中的真实事件，Settings 页面与 Rust 配置的双向同步。
- Android/iOS 原生插件与 Rust 核心的实际桥接。
- 安装包图标、代码签名、发布流水线和多平台真机验收。

## 架构与数据流

项目将“判断内容”和“访问系统”严格分开：

```text
React 页面
    │
    ▼
guardian-api.ts
    │ Tauri invoke
    ▼
Tauri commands / GuardianState
    │
    ▼
ProtectionCoordinator
    ├── RuleEngine：纯规则计算，不访问系统剪贴板
    ├── ClipboardAdapter：读取、写入、清除和能力声明
    ├── GuardianConfig：保护开关和默认设置
    └── 后续接入 EventStore / Scheduler / Notification
```

`guardian-core` 不依赖 Tauri 和操作系统 API。`guardian-platform` 不决定内容是否敏感。`guardian-service` 负责把核心决策转换成平台动作，但不会把原始剪贴板内容放入返回结果。Tauri 层只负责应用生命周期、状态和命令桥接。

动作严格程度集中定义为：

```text
Allow < Notify < AskUser < Mask < Replace < ClearAfter < ClearImmediately
```

当前协调层对动作的处理如下：

| 动作 | 当前行为 |
| --- | --- |
| `Allow` | 不修改剪贴板 |
| `Notify` | 返回“需要通知”的执行计划，尚未发送系统通知 |
| `AskUser` | 返回“需要用户确认”的执行计划，尚未显示确认窗口 |
| `Mask` | 通过适配器将文本替换为保留首尾字符的脱敏结果 |
| `Replace` | 通过适配器写入规则指定的替换文本 |
| `ClearAfter` | 返回延时清除计划，尚未启动定时器 |
| `ClearImmediately` | 立即调用适配器清除剪贴板 |

## 项目结构概览

这里只说明根目录文件和一级目录的职责。子目录中的具体文件以代码和模块注释为准，避免 README 随内部重构频繁失效。

### 根目录文件

| 路径 | 用途 |
| --- | --- |
| `Cargo.toml` | Rust workspace 清单，统一成员、版本、许可证和共享依赖。 |
| `package.json` | npm workspace 清单，提供开发、类型检查、前端构建和 Tauri 命令。 |
| `package-lock.json` | 锁定前端依赖树，保证本地与 CI 安装结果一致。 |
| `README.md` | 记录项目状态、架构、安全约束、运行方式和开发路线。 |
| `LICENSE` | 项目许可证正文。 |
| `.gitignore` | 排除依赖、编译产物、日志和本地临时文件。 |
| `rustfmt.toml` | Rust 代码格式化规则。 |

### 一级目录

| 目录 | 用途 |
| --- | --- |
| `apps/` | 可运行应用。目前包含 Tauri 2 + React 客户端和对应的 Rust 后端入口。 |
| `crates/` | Rust 业务模块，分别承担核心模型与规则、默认规则、平台抽象、服务编排和存储模型职责。 |
| `schemas/` | 自定义规则和配置的 JSON Schema。 |

### 生成内容

`node_modules/`、`apps/guardian-ui/dist/`、`target/`、Tauri 生成文件和 TypeScript 构建缓存都可以重新生成，不属于业务源码，不应手工维护。

## 环境要求

- Node.js 24 或兼容版本。
- npm 11 或兼容版本。
- Rust stable、`rustc` 和 `cargo`。
- Tauri 2 在目标系统上的构建依赖。
- Windows：WebView2 和 MSVC 构建工具。
- macOS/iOS：Xcode command line tools；移动端开发需要完整 Xcode。
- Linux：发行版对应的 WebKitGTK、GTK 和系统构建依赖。
- Android：Android Studio、SDK、NDK 和符合 Tauri 2 要求的 Java/Kotlin 环境。

项目不会自动进行全局工具安装。如果缺少 Rust 或平台 SDK，请先安装对应官方工具链，再执行验证命令。

## 安装与运行

安装前端依赖：

```bash
npm install
```

浏览器界面预览：

```bash
npm run dev
```

浏览器预览不会访问系统剪贴板，只运行 `guardian-api.ts` 中的本地演示 fallback。

Tauri 桌面开发：

```bash
npm --workspace apps/guardian-ui run tauri dev
```

当前真实桌面适配器仍返回 `Unsupported`，所以 Tauri 界面可调用 Rust 文本扫描命令，但不具备后台剪贴板保护。

## 验证命令

Rust 格式、编译与测试：

```bash
cargo fmt --check
cargo check --workspace
cargo test --workspace
```

前端类型检查与生产构建：

```bash
npm run typecheck
npm run build
```

Tauri 打包：

```bash
npm --workspace apps/guardian-ui run tauri -- build --bundles nsis
```

本次实现环境的验证状态：

- `npm run typecheck`：通过。
- `npm run build`：通过。
- `cargo fmt --check`：通过。
- `cargo check --workspace`：通过。
- `cargo test --workspace`：通过，共 26 个单元测试。
- Tauri Windows release EXE：构建并启动验证通过。
- Tauri NSIS 单文件安装程序：构建通过。

## 自定义规则示例

```json
{
  "id": "custom.demo-token",
  "name": "虚构示例 token",
  "enabled": true,
  "priority": 50,
  "matcher": {
    "type": "regex",
    "pattern": "\\bdemo-token-[A-Za-z0-9]{8}\\b"
  },
  "conditions": {
    "content_types": ["text"],
    "max_length": 4096,
    "case_sensitive": true
  },
  "action": {
    "type": "mask",
    "preserve_start": 4,
    "preserve_end": 2,
    "replacement": "****"
  },
  "risk_level": "medium"
}
```

正则规则必须声明最大扫描长度。虽然 Rust `regex` crate 避免了传统回溯型正则的许多灾难性回溯问题，项目仍然限制扫描长度，避免单条规则造成过高资源消耗。

## 用户协议和本地数据

首次打开程序时必须阅读并明确同意用户协议，未同意时扫描和规则界面不会加载。用户可以从侧栏重新查看协议或撤回同意。

程序不会保存或上传被扫描的剪贴板原文。程序只在以下明文 JSON 文件中保存必要配置：

`下载/Clipboard Guardian/guardian-data.json`

- 已同意的协议版本号。
- 用户主动创建的自定义规则配置。

自定义规则可能包含匹配文本，因此不应直接写入真实密码、私钥或账号。该文件位置透明、便于用户查看、备份或删除，但它没有加密，不能当作秘密存储。删除该文件会清除协议状态和自定义规则。浏览器预览模式只把这些数据保存在当前页面内存中，刷新页面后即清除，不使用 `localStorage`。

## Windows 打包

生成应用图标：

```bash
npm --workspace apps/guardian-ui run tauri -- icon app-icon.svg
```

生成一个可分发的 NSIS 安装程序：

```bash
npm --workspace apps/guardian-ui run tauri -- build --bundles nsis
```

Tauri 原始产物生成在 `target/release/`，交付用 EXE 和安装程序会复制到根目录的 `release/`。该目录被 Git 忽略，可以删除并随时重新构建。未签名的本地测试版本可能触发 Windows SmartScreen 提示。
