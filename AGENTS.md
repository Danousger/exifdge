# AGENTS.md — AI 助手项目说明

目的：为 AI 编程代理提供快速、可操作的仓库概览，涵盖启动/打包命令、架构边界、关键文件位置和常见陷阱。

快速命令
- **前端开发**: `npm run dev` — 启动 Vite 开发服务器（默认端口 1421）。
- **完整桌面调试（Tauri）**: `npm run tauri -- dev` — 启动 Tauri（会触发 `beforeDevCommand`，即 `npm run dev`）。
- **构建前端**: `npm run build` — TypeScript 检查并打包前端。
- **构建桌面应用**: `npm run tauri -- build` — 触发 `beforeBuildCommand`（`npm run build`）并执行 Tauri 打包。
- **预览已构建前端**: `npm run preview`。
- **安装依赖（CI）**: `npm ci`。

项目架构（简要）
- 前端: React + TypeScript + Vite，源码位于 [src](src/)。组件位于 [src/components](src/components/)。
- 桌面后端: Tauri（Rust），源码位于 [src-tauri](src-tauri/)，配置为 [src-tauri/tauri.conf.json](src-tauri/tauri.conf.json)。
- 构建配置: [vite.config.ts](vite.config.ts)、[package.json](package.json)、[src-tauri/Cargo.toml](src-tauri/Cargo.toml)。

关键文件
- 配置与脚本: [package.json](package.json)
- Vite 配置: [vite.config.ts](vite.config.ts)
- 前端入口: [src/main.tsx](src/main.tsx) 与 [src/App.tsx](src/App.tsx)
- 组件: [src/components](src/components/)
- Tauri 配置: [src-tauri/tauri.conf.json](src-tauri/tauri.conf.json)
- Rust 后端: [src-tauri/Cargo.toml](src-tauri/Cargo.toml), [src-tauri/src/main.rs](src-tauri/src/main.rs)
- CI: [.github/workflows/build-macos.yml](.github/workflows/build-macos.yml)

约定与注意点
- TypeScript 在严格模式下编译（见 `tsconfig.json`）。
- Vite server 监听端口 `1421`，HMR 可配置为 `1422`（见 `vite.config.ts`）。
- `vite` 的文件监视忽略 `src-tauri`，避免触发重复构建。
- Tauri 的 `frontendDist` 指向 `../dist`（见 `tauri.conf.json`），打包时需先构建前端。
- 必需工具：Node（CI 使用 Node 22）、npm、Rust 工具链（stable）、`@tauri-apps/cli`。
- 图标与打包资源位于 `src-tauri/icons/`；缺失会影响打包产物。
- 安全：`csp` 在配置中为 `null`，生产打包时请评估风险。

测试与格式化
- 当前仓库未配置测试、ESLint 或 Prettier（无相关脚本）。

建议的下一步自定义（可选）
- 创建 `/.github/copilot-instructions.md` 或扩展本文件，加入常见开发流程（例如如何交叉构建 macOS/aarch64）。
- 新建 skill：`tauri-build`，自动化常见打包与签名步骤的检查清单。

维护者备注：本文件只包含 AI 代理需要的核心信息；更详尽的开发者文档应放在仓库根部的 `README.md` 或 `docs/`。 
