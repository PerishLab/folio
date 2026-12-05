# Folio

工作开始时及交付或关闭 Issue 前，均须阅读规范的 [PerishLab delivery governance](https://github.com/PerishLab/.github/blob/main/GOVERNANCE.md)。该文件拥有组织级 Issue、拉取请求与验收政策；本文件只保留本仓章程与硬约束，禁止复写组织法源。

## Question

如何以可信 Rust 代码声明设置、在原生 Keel 用户文档中持久化偏好，并经显式 API 投影求值结果，使浏览器只消费结果与提交意图，而不再本地重算继承、策略、权限或有效值？

## Responsibility

Folio 拥有代码声明的设置、上下文求值与显式 API 结果。Radicula 拥有文档取值、精确路径、存在性与原子编辑。Keel 拥有资源身份、权限、生命周期与文档执行。Ensign 证明外部身份。Design 渲染受控组件属性与用户意图。

- `crates/lib` 发布公开 crate `folio`：声明、可信代码策略、求值、用户文档与限定外部身份映射；只接受显式路径与输入，不做环境或配置发现。
- `crates/api` 拥有 HTTP 投影与可执行体 `folio-api`；仅该可执行体经 Radicula Cascade 与 Plumb 前缀/取值解析配置（`FOLIO_`）。
- `apps/web`（`@perishlab/folio-web`）为独立 Svelte + `@perishlab/design` 表面：全域设置中心 `/`、Tags `/tags`、Templates `/templates`、结构化个人文档 `/documents`、OIDC PKCE 回调 `/callback`；资源访问令牌（`resource=folio`）仅驻浏览器内存，运行时 OIDC 参数读自 `/client.json`。
- 首发产物：`folio` crate、Linux `folio-api`、双 OCI（`perishlab/folio`、`perishlab/folio-web`）与 `charts/folio`；运行时配置与公开 JWKS 由调用方挂载。

## Invariants

- **文档与求值**：每位用户一份原生 keel-document；`shared` 与应用映射存放已声明值，缺席表示继承，`reset` 移除声明，允许时显式 `null` 仍为值。求值次序为 default → shared → application override → trusted code policy。API 结果携带可见 `options`、两侧声明态、`effective`、`source`、`editable` 与单一文档 `revision`；`editable` 描述所选应用上下文的可信策略，每次变更仍经操作者原生 Keel Face。
- **批改与投影**：变更批对声明与应用 scope 全量校验，计算一份候选文档并以 expected-head 一次发布；同用户文档内变更同提交。聚合读与已认证偏好文档的 shared/可选应用视图均来自同一快照；条件写在发布前核验两侧请求视图并返回已提交 revision。`/v1/me/settings` 与 `/v1/me/documents/preferences`、`workbench`、`tags`、个人结构化文档路由保持各自契约；`tone=light|dark` 仅为每请求设备事实，从不入库。
- **身份与密钥**：数字形态的外部 subject 仍为外部字符串；限定 issuer+subject 映射到本地冻结 Actor 行。匿名原生注册仅在 API 核验精确配置 issuer 与 resource audience 的 Ensign ES256 访问令牌后可达。JWT 签名密钥与持有的登录 bearer 永不进入 Folio；配置 JWKS 仅含可信公钥。Genesis 播种注册与仅所有者文档创建授权；运行时身份查找走匿名原生 face，文档效果走已映射操作者 face。API 暴露设置与文档操作，不暴露通用 Keel 资源。
- **根与进程**：`folio-api bootstrap` 初始化空数据根或核验已完整根；Genesis 在 Keel 注册可信 meta-schema 与 theme 等模板版本，schema 入原生 store；磁盘 format marker 记录成功 bootstrap，`serve` 核验 marker 与初始版本绑定。部分或冲突根保留证据并拒绝；`format`、`estate.sqlite3` 与 `documents/` 必须同根保管。一进程一根；SIGINT/SIGTERM 排空请求后退出；`/health` 执行真实原生资源读；公开错误仅稳定类别，驱动细节不进响应体。
- **主题投影**：内建声明含 `theme.family` 与 `theme.tone` 及内建 `ensign`/`folio` 应用 scope（加配置 `apps` slug）。主题目录响应可带 `presentation`（`system`/`tone`/`basis`）交 Design Shell；持久 `system` 偏好在服务端解析，浏览器不重算。`theme.family` 历史值 `google` 仍可解析并映射为 `google-accounts`。
- **源码与交付**：源码无注释；命名、函数与模块遵守 Ectropy；仅为必要外部接口增词汇。使用 Issue 的 Concord Member 与精确 Claims；普通 Git 钩子承载 Guard，Concord 证明 Boundary 并交付源码；着陆前跑全量适用 Guard。Cargo 清单版本保持 `0.0.0`，Wharf 绑定发布。

## Non-goals

- 不在 `folio` 库内发现环境或配置；不把浏览器当作继承、策略、权限或有效值的第二权威。
- 不接收或挂载 Ensign 签名密钥、sudo 保管物或登录 bearer；不把 JWKS 以外的密钥材料写入 Folio 进程。
- 不经 API 暴露通用 Keel 资源面；不承诺跨用户事务或分布式存储。
- 不复写组织级 Issue/PR/验收/发布政策；不绕过 Plumb/Wharf 手工发布。

## Authorities

- [README.md](README.md)：公开运行、API、偏好文档、scope/workbench/templates/结构化文档与嵌入部署导读；行为细节以它与源码为准，本章程不复写这些表面。
- [plumb.toml](plumb.toml)：`[identity]`、座位与文件白名单、发布介质（cargo/oci/chart）、sidecar 本地拓扑。
- `.plumb/affirmed.toml`：根章程与 Plumb 规则的 affirm 摘要。
- [GOVERNANCE.md](https://github.com/PerishLab/.github/blob/main/GOVERNANCE.md)：组织级交付治理。

### Gaps

公开契约与部署细节以 README 与经裁决源码为准；引擎能力缺口分别向上游 `keel`、`radicula`、`ensign`、`design` 提 Issue，禁止在本仓拼装替代账本或第二求值面。

## Verification

- 基线与变更：`plumb doctor .`、`plumb guard`（或 pre-commit 钩子对精确暂存树的证明）、适用的 `cargo fmt`/`clippy`/`test --locked`、`ectropy .`，以及触及 Web 时的 `pnpm` 检查/构建；以退出码为准。
- 修改 `AGENTS.md` 或 `plumb.toml` 后执行 `plumb affirm --write`，确认零 `document.charter-skeleton`、`document.unstructured-whitelist`、`document.bailiwick-indexed`、`structure.seat-affirmed` 或 `unknown to the skeleton` 发现。
- `@perishlab/*` 依赖经 Runseal `liberte` 档案注入的 npm/GitHub 凭据安装；提交须携带 `Plumb-Guard-Proof`，禁止 `--no-verify`。

## Exit

设置声明、用户文档快照、求值优先级或 HTTP 投影契约变更均已附带测试并经 `plumb guard` 与 `ectropy .` 验证通过；`plumb affirm` 记录与 `plumb.toml` 权威边界保持一致；产物经 Concord 精确 Claims 着陆并由 Wharf 从已合并主线完成 Cargo、OCI 镜像与 Helm Chart 发布绑定，无未跟踪残留或未登记外部依赖。
