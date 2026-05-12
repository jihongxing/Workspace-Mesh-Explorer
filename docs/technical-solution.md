# Workspace Mesh Explorer (WME) 技术方案

## 1. 文档目标

本文档用于将产品需求转化为可执行的 Rust 工程方案，明确系统架构、模块边界、数据模型、事件流与 MVP 实现策略。

## 2. 技术目标

WME 的技术设计需要满足以下目标：

- 纯 Rust 技术栈
- 轻量级本地桌面工具形态
- 支持多项目并行管理
- 支持文件系统实时监听与状态同步
- UI 与状态逻辑解耦
- 为搜索、Git、AI 与插件化扩展预留演进空间

## 3. 技术选型

## 3.1 UI 层

- 框架：`egui`
- 原因：纯 Rust、无需 Web runtime、适合工具型桌面应用、Immediate Mode UI 易于快速迭代，并且与状态驱动渲染模型契合

## 3.2 文件系统监听

- 框架：`notify`
- 监听事件：`Created`、`Modified`、`Deleted`、`Renamed`

## 3.3 基础配套能力

- 路径处理：`std::path::PathBuf`
- 时间：`std::time::SystemTime`
- 并发通信：`std::sync::mpsc` 或 `crossbeam-channel`
- 哈希：基于文件内容或元数据的轻量级哈希
- 语法高亮：可在 v1 使用轻量实现，后续替换为独立高亮模块

## 4. 总体架构

系统采用“状态中心 + 事件总线 + 即时渲染 UI”的结构：

1. 文件系统层负责扫描、监听、生成文件事件
2. 状态管理层负责维护项目、文件树、文件状态与查看器状态
3. UI 层在每一帧读取当前状态并渲染三栏界面
4. UI 交互动作转为 UI 事件，再回写到状态层

## 5. 架构分层

## 5.1 Workspace Layer

职责：

- 管理多个项目注册信息
- 维护 Active Project
- 汇总项目级状态

建议模块：

- `WorkspaceManager`
- `ProjectRegistry`

## 5.2 File System Layer

职责：

- 初始文件索引
- 文件树构建
- 文件监听接入
- 文件哈希与状态检测

建议模块：

- `FileIndexer`
- `WatcherService`
- `FileStateCache`

## 5.3 State Layer

职责：

- 持有应用运行时核心状态
- 响应文件事件与 UI 事件
- 驱动 UI 重绘

建议模块：

- `AppState`
- `ProjectState`
- `ViewerState`
- `SelectionState`

## 5.4 UI Layer

职责：

- 三栏布局渲染
- 接收用户交互
- 触发 UI 事件

建议模块：

- `layout`
- `panels::workspace_panel`
- `panels::file_tree_panel`
- `viewer`

## 5.5 Viewer Layer

职责：

- 标签管理
- 分屏布局管理
- 文件内容加载
- 外部变更提示与 reload

建议模块：

- `TabManager`
- `SplitLayout`
- `FileViewModel`

## 6. 推荐工程目录

```text
src/
├── app/
│   ├── workspace.rs
│   ├── project.rs
│   └── state.rs
│
├── fs/
│   ├── watcher.rs
│   ├── indexer.rs
│   └── file_state.rs
│
├── ui/
│   ├── layout.rs
│   ├── panels/
│   ├── viewer/
│   └── tabs.rs
│
├── core/
│   ├── event_bus.rs
│   ├── diff.rs
│   └── models.rs
│
└── main.rs
```

## 7. 核心数据模型

## 7.1 文件状态模型

```rust
use std::path::PathBuf;
use std::time::SystemTime;

pub struct FileState {
    pub path: PathBuf,
    pub last_modified: SystemTime,
    pub hash: u64,
    pub dirty: bool,
    pub deleted: bool,
    pub is_new: bool,
}
```

说明：

- `dirty`：表示文件内容与上次已知状态不一致
- `deleted`：表示文件已被移除，但状态仍保留用于 UI 展示
- `is_new`：表示该文件是新增进入索引的文件

## 7.2 项目状态模型

```rust
use std::path::PathBuf;

pub enum ProjectHealth {
    Normal,
    Changed,
    Broken,
}

pub struct ProjectState {
    pub id: String,
    pub name: String,
    pub root: PathBuf,
    pub health: ProjectHealth,
}
```

## 7.3 文件树节点模型

```rust
use std::path::PathBuf;

pub enum NodeKind {
    Directory,
    File,
}

pub struct FileTreeNode {
    pub path: PathBuf,
    pub name: String,
    pub kind: NodeKind,
    pub expanded: bool,
    pub children: Vec<FileTreeNode>,
}
```

v1 可先使用树形结构直存，后续若项目规模变大，可切换为“索引表 + 视图投影”模式以优化更新性能。

## 7.4 查看器状态模型

```rust
use std::path::PathBuf;

pub struct ViewerTab {
    pub id: String,
    pub path: PathBuf,
    pub title: String,
    pub dirty: bool,
    pub deleted: bool,
}

pub enum SplitDirection {
    Horizontal,
    Vertical,
}
```

## 8. 事件系统设计

事件总线用于解耦“文件系统变化”和“用户交互”。

## 8.1 文件事件

```rust
use std::path::PathBuf;

pub enum FileEvent {
    Created { path: PathBuf },
    Modified { path: PathBuf },
    Deleted { path: PathBuf },
    Renamed { from: PathBuf, to: PathBuf },
}
```

## 8.2 UI 事件

```rust
use std::path::PathBuf;

pub enum UiEvent {
    OpenFile { path: PathBuf },
    OpenFiles { paths: Vec<PathBuf> },
    CloseTab { tab_id: String },
    SwitchProject { project_id: String },
    RefreshProject { project_id: String },
    ReloadFile { path: PathBuf },
}
```

## 8.3 事件流原则

- 文件系统层只发出事实事件，不直接操作 UI
- UI 层只发出交互事件，不直接改写底层监听逻辑
- 状态层统一消费事件并完成状态变更

## 9. 状态同步机制

## 9.1 基本流程

1. 项目被添加后，索引器扫描根目录并建立初始文件树
2. 监听服务为项目根目录注册 watcher
3. watcher 收到事件后转为内部 `FileEvent`
4. 状态层更新 `FileStateCache`、文件树和查看器状态
5. UI 在下一帧读取最新状态并完成刷新

## 9.2 状态变化规则

| 文件事件 | 状态层处理 | UI 行为 |
|---|---|---|
| `Modified` | 更新 `last_modified`、重算 hash、标记 `dirty=true` | 文件树显示黄色；已打开标签显示 dirty |
| `Deleted` | 标记 `deleted=true` | 文件树显示红色；标签提示文件已删除 |
| `Created` | 新增 `FileState`、写入文件树 | 文件树加入新节点并显示蓝色或新文件标记 |
| `Renamed` | 更新路径映射并迁移状态 | 文件树路径更新；已打开标签同步新路径 |

## 9.3 去抖与合并策略

文件系统监听经常产生高频重复事件，建议增加轻量缓冲机制：

- 按路径短时间窗口合并重复事件
- `Modified` 可延迟几十毫秒聚合后统一处理
- `Renamed` 优先按成对事件处理，避免误判为删除加创建

这能减少 UI 抖动与无效重绘。

## 10. 文件监听设计

## 10.1 WatcherService 职责

- 为每个项目注册 watcher
- 接收底层通知并映射为统一内部事件
- 管理 watcher 生命周期
- 在路径失效时通知项目层变更为 `Broken`

## 10.2 初始索引与持续监听的关系

建议采用“两阶段机制”：

- 阶段一：项目添加时执行完整索引，建立初始快照
- 阶段二：索引完成后进入持续监听，增量更新状态

该方案比纯事件驱动更稳定，因为 watcher 不能替代首次完整扫描。

## 11. 文件查看器设计

## 11.1 v1 设计原则

- 只读优先
- 标签优先于重复打开
- 分屏只处理展示，不承担复杂同步编辑逻辑

## 11.2 标签管理

建议规则：

- 同一路径只维护一个主标签实例
- 再次打开时优先聚焦已有标签
- 批量打开时按选择顺序创建标签

## 11.3 分屏布局

v1 可采用简化模型：

- 单区视图
- 左右分屏
- 上下分屏

避免在 v1 引入可无限嵌套的复杂布局树，先保证操作简单与状态可靠。

## 11.4 外部变更处理

已打开文件收到 `Modified` 事件时：

- 标签显示 dirty 标识
- 查看区域提示“文件已在外部变化”
- 用户可点击 `Reload`
- 若启用缓存内容，可在 reload 后替换显示内容

## 12. UI 渲染模型

WME 采用 `egui` 的 Immediate Mode 模式：

```text
UI Frame
  -> read state
  -> render panels
  -> collect interactions
  -> emit UI events
  -> update state
```

设计优点：

- 逻辑直观
- UI 与状态流一致
- 适合工具型产品快速迭代

需要注意：

- 不要在渲染代码中直接做重型 IO
- 文件读取、索引和监听处理应尽量在独立逻辑层完成

## 13. 模块职责建议

## 13.1 `app/workspace.rs`

- 管理项目注册、移除与激活切换
- 汇总项目级状态

## 13.2 `app/project.rs`

- 管理单项目运行态
- 持有文件树、索引与 watcher 关联

## 13.3 `app/state.rs`

- 应用级总状态入口
- 统一处理 `FileEvent` 和 `UiEvent`

## 13.4 `fs/indexer.rs`

- 遍历目录
- 过滤不需要纳入视图的路径
- 生成初始树与状态缓存

## 13.5 `fs/watcher.rs`

- 包装 `notify`
- 将底层事件规范化为内部事件

## 13.6 `fs/file_state.rs`

- 管理文件状态与哈希更新逻辑
- 提供状态查询接口

## 13.7 `core/event_bus.rs`

- 定义事件通道
- 统一订阅与分发方式

## 13.8 `core/diff.rs`

- v1 可先提供最小接口
- v2 再扩展为真实 diff 渲染支持

## 14. 错误处理策略

建议为以下错误建立明确处理路径：

- 项目根路径不存在
- watcher 注册失败
- 文件读取失败
- 权限不足
- 文件重命名或删除导致路径失效

处理原则：

- 保留可见状态，不静默吞错
- 优先在项目级或文件级打状态标记
- 错误信息应可用于后续日志与调试

## 15. MVP 实施建议

建议按以下顺序推进：

1. 建立应用骨架与三栏 UI 占位
2. 完成项目注册与激活切换
3. 完成目录索引与文件树渲染
4. 完成文件打开、标签切换与只读内容显示
5. 接入 `notify`，完成文件状态同步
6. 补齐 reload、删除提示与项目异常状态

这个顺序可以优先验证主链路，避免一开始陷入分屏、diff 或复杂交互细节。

## 16. 后续扩展预留

## 16.1 Git 感知层

可在状态层旁路新增：

- Git 状态缓存
- 分支信息
- 未提交文件标记

避免将 Git 逻辑直接耦合进文件树基础模型。

## 16.2 搜索系统

建议独立为搜索子模块：

- 文件名模糊搜索
- `ripgrep` 内容搜索
- 搜索结果与文件树/查看器联动

## 16.3 AI 理解层

建议以“只读分析服务”方式接入：

- 项目结构总结
- 文件变更解释
- 提交说明生成

这样可以保持 WME 的“状态中枢”定位，不破坏主架构纯净度。

## 16.4 AI IDE 演进预留

如果项目后续沿“AI 原生编程工作台”方向演进，建议在现有架构之上新增以下层次：

- Editable Buffer Layer
  - 承载文件编辑、未保存状态、本地 patch 与冲突提示
- Diff / Patch Workflow Layer
  - 承载 AI 生成变更、用户 review、accept / reject、局部采纳
- Task Runner Layer
  - 承载终端命令、构建、测试、lint 与脚本执行
- Diagnostics Layer
  - 汇总编译错误、lint 结果、测试失败并映射回文件与行号
- Agent Runtime Layer
  - 承载大模型会话、子任务调度、上下文装配与长期执行
- Spec Orchestration Layer
  - 对接 JiSpec，将 spec 转为 task、code、verify 闭环
- Semantic Index Layer
  - 承载项目语义索引、符号关系、跨文件引用跳转与会话记忆

建议原则：

- 这些层次在 v1 不强行落地，但后续扩展时应尽量以独立模块接入
- Viewer、State、EventBus 应避免写死为只读模型，以便未来平滑接入编辑与 patch 能力
- Task Runner、Diagnostics 与 Agent Runtime 应共享统一的任务上下文模型，避免后期多套执行链并存

## 16.5 未来关键模块方向

若进入 AI IDE 阶段，建议新增或扩展以下模块：

- `src/editor/`
  - 文本编辑、buffer、selection、undo/redo、保存策略
- `src/diff/`
  - patch 模型、diff 渲染、accept / reject 工作流
- `src/terminal/`
  - 命令执行、日志输出、任务面板
- `src/diagnostics/`
  - 编译错误、lint、测试结果聚合
- `src/agent/`
  - 对话状态、子任务、模型调用、上下文记忆
- `src/spec/`
  - JiSpec 视图、任务映射、验收追踪
- `src/index/`
  - 语义索引、引用关系、项目知识缓存

## 17. 技术结论

WME 最适合采用“egui + notify + 状态中心 + 事件总线”的纯 Rust 架构。这个方案足够轻量，能够支撑 v1 的多项目浏览与状态同步目标，同时也为未来扩展为开发者工作空间的状态中枢提供清晰的演进路径。
