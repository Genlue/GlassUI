# GlassUI 长期愿景、设计哲学与理想架构

**版本：3.0（最终架构宪章）**  
**制定日期：2027-01-02**  
**项目定位：面向多平台的声明式 UI Framework 与统一设计系统**  
**适用范围：GlassUI 核心架构、Windows 实现、Android 实现、macOS 原生映射，以及所有后续 AI 辅助开发**

---

## 文档性质与使用规则

本文件定义 GlassUI 的长期目标、架构原则、职责边界、平台策略和渐进演进方向。它是长期架构依据，不是一次性开发清单，也不代表文中所有能力已经实现。

必须区分以下三类信息：

1. **当前事实（Current Reality）**：由当前源码、公开 API、可执行测试和平台运行结果证明的能力。
2. **长期目标（Target Architecture）**：GlassUI 希望逐步建立的能力和架构契约。
3. **平台映射（Platform Mapping）**：目标能力在 Windows、Android、Apple 平台上的具体实现方式及支持程度。

本文件中的规范用语含义如下：

- **必须（MUST）**：架构正确性、兼容性、安全性或可访问性所必需的约束。
- **应该（SHOULD）**：默认应遵循；只有存在明确技术理由时才允许偏离，并记录原因。
- **可以（MAY）**：按实际需求选择，不构成必须实现的承诺。
- **计划（PLANNED）**：长期目标，不能被描述为当前已实现。

当本文件与当前源码、公开 API 或测试结果不一致时，不得通过假定愿景已经实现来解释差异。必须先确认事实，再决定是否更新实现或修订文档。

本文件允许随项目成熟而修订，但修改必须保持目标一致、概念准确、职责清晰、平台边界明确，并避免不必要的整体重写。

---

# 一、终极愿景与项目定位

## 1.1 GlassUI 要成为怎样的系统

GlassUI 不应长期停留在一组按钮、卡片、菜单、模糊和 Liquid Glass 效果的集合。它的长期方向是成长为一套开放、可组合、具有一致设计语言和成熟开发体验的声明式 UI Framework。

Apple SwiftUI 是 GlassUI 最重要的架构与设计参考之一。GlassUI 应理解并借鉴其核心思想：

- 声明式界面描述与组合式 API。
- 组件身份、状态所有权和数据驱动更新。
- 环境值与依赖向子树传递。
- 统一的布局测量、位置分配和自定义布局扩展。
- 样式、修饰器与语义角色。
- 状态变更事务、动画与过渡。
- 焦点、输入、呈现、系统交互和无障碍。
- 自适应窗口与平台能力集成。

但 GlassUI **不是 SwiftUI 的 Rust/Kotlin 翻版，也不以复制 SwiftUI 的 API 名称为目标**。它必须结合 Rust、Kotlin、Compose、Windows 图形栈和 Apple 原生框架的实际能力，形成适合自身的架构。

最终目标是让开发者使用 GlassUI 时，能够像使用成熟的原生声明式 UI 框架一样自然：开发者主要描述界面结构、组件语义、数据、交互和布局意图；框架负责状态协调、布局、事件路由、焦点、动画、绘制及系统集成等通用工作。高级开发者仍可在必要时访问底层能力。

## 1.2 当前产品定位与长期目标的区别

截至本文件制定日期，GlassUI 的实际项目形态是：

- **Windows**：以 Rust 原生图形实现为主，包含 `glass-core`、`glass-win`、`glass-ui`，并已有 `glass-view` retained 声明式视图层。
- **Android**：以 Kotlin / Kotlin Multiplatform 和 Compose 声明式体系为主，拥有材质、模糊、玻璃组件、形状及图标等模块。
- **macOS**：以原生 SwiftUI 作为设计和 API 映射目标；当前仓库不应被描述为已经提供一套与 Windows 同构的 macOS UI Runtime。

因此，GlassUI 的长期愿景可以是完整的声明式 Framework，但不能让任何人或 AI 把未来目标误认为当前已具备的功能。当前架构应从已有模块渐进演进，而不是为追求架构图上的完整性推倒重来。

## 1.3 衡量长期成功的标准

GlassUI 的成功不以组件数量或 API 数量衡量，而以以下能力衡量：

- 开发体验自然、声明式、可组合。
- 状态、身份、生命周期和更新行为正确。
- 设计语义统一，主题和外观具有环境适应能力。
- 布局和交互具有通用扩展能力。
- 材质表现有质量，同时具备可靠降级路径。
- 无障碍和输入法等系统能力不是事后补丁。
- 各平台使用恰当的原生技术，而不是被迫共享实现。
- API 稳定、性能可测、测试可靠、文档可信。
- 新能力能够逐步加入，不必反复重写既有架构。

---

# 二、核心设计原则

## 2.1 声明式优先

新增功能应该优先设计声明式 API。开发者描述界面应具备的结构、语义和状态，而不是逐步指挥绘制、坐标计算或 GPU 提交。

理想 API 风格示意：

```rust
VStack::new()
    .spacing(16)
    .children([
        Text::new("Welcome")
            .style(TextStyle::Title),
        Button::new("Continue")
            .style(ButtonStyle::Prominent)
            .on_click(continue_action),
    ])
    .padding(20)
```

以上仅表达目标开发体验，不是当前 API 契约，也不要求照搬类型或方法名称。真实 API 必须服从 Rust 的所有权、生命周期、类型系统和现有架构。

声明式不等于禁止命令式底层操作。框架应为高级用例保留自定义绘制、原生互操作及必要的低层扩展入口，并明确这些入口与正常声明式生命周期的边界。

## 2.2 组件组合优先于组件堆砌

组件应当是可自由组合的构建块，而不是只能按固定方式使用的成品控件。开发者应能基于现有基础组件创建自己的组件、容器和应用结构。

必须区分：

- **组件组合能力**：通过已有组件、容器和修饰器构建新的组件。
- **底层扩展能力**：在确有需求时扩展测量、布局、绘制、事件、语义或原生宿主等基础能力。

普通自定义组件不应要求修改框架核心；但也不应为了一个特殊组件，就过早将所有内部机制抽象成庞大插件系统。

## 2.3 语义优先，视觉实现其次

组件首先表达用途、角色、状态和交互意图，最终视觉由 Theme、Environment、Component Style 和平台实现共同决定。

例如，同一个 `Prominent` Button 在不同平台可以有不同的细节表现，但其重要操作语义、交互状态、可访问名称和行为应一致。

组件不应把自身语义硬编码成某个固定 RGB、某个固定材质或某个固定 GPU 效果。

## 2.4 状态驱动与稳定身份

状态变化应自动驱动相关界面更新。框架必须区分视图描述重新求值、Runtime 节点协调、布局失效和最终绘制更新；它们不是同一件事。

状态保留取决于稳定身份，而不是仅取决于节点在树中的偶然位置。动态集合必须支持稳定元素身份，避免插入、删除或移动时把编辑状态、焦点、动画或控件状态错误地转移到其他元素。

不应为了追求理论上的零重建而引入没有性能依据的复杂依赖图。应先保证身份与状态正确，再根据 profiling 结果逐步提高更新粒度。

## 2.5 环境驱动而不是每个组件自行决定一切

子组件默认继承父级环境；必要时可以在局部作用域内覆盖。环境应提供主题、外观、字体、可访问性、方向、平台和窗口等上下文。

开发者应优先表达语义意图，例如主要前景、次要前景、表面、强调色和材质角色，而不是为每个组件手工指定浅色、深色、禁用、悬停、按压和选中等全部颜色。

框架必须提供合理默认值，同时允许明确的自定义颜色、样式和平台能力覆盖。

## 2.6 平台原生性优先于实现形式统一

跨平台统一的是设计契约、组件语义、状态定义、交互意图和开发体验；不要求统一 UI Runtime、控件内部结构、窗口管理、事件循环或 GPU 渲染器。

平台已有成熟能力时，应优先集成，而不是为了“所有代码看起来一样”重复实现。

## 2.7 无障碍、输入和系统能力属于架构

无障碍语义、键盘焦点、文本输入、IME、剪贴板、拖放、窗口活动状态和系统呈现能力，必须从组件与 Runtime 设计阶段考虑，不得被视为最后才追加的装饰功能。

## 2.8 渐进演进与兼容优先

所有架构演进必须以当前代码为起点。优先扩展和复用已有机制，只有当现有抽象无法合理承担新职责时才调整架构。

不得为了 API 名称像 SwiftUI、为了架构图更整齐或为了增加功能数量而进行没有充分理由的大规模重写。

---

# 三、SwiftUI 参考原则：学习机制，不复制表面

## 3.1 SwiftUI 27 的定位

本文件所说的 SwiftUI 27，指 Apple 面向 2027 系统版本及 Xcode 27 的 SwiftUI 发展阶段。Apple 的 WWDC26 官方资料展示了这一阶段的外观、文档、工具栏、呈现、交互和数据流改进。

GlassUI 应依据 Apple 官方公开 API 和开发者资料理解其能力，不能把猜测的内部实现、非公开细节或 GlassUI 自己的参数说成 SwiftUI API。

## 3.2 值得借鉴的核心能力

### View 与组合

SwiftUI 的 `View` 及结果构建机制提供声明式组合模型。GlassUI 可以使用 Rust 自身适合的 `Element`、函数式组件、Builder 或其他结构，但应确保组件能够组合、包装、条件化和复用。

### State、Binding 与 Observation

必须区分三种职责：

- **State**：由特定所有者持有的可变状态。
- **Binding**：让子组件读写由其他所有者管理的状态。
- **Observation**：跟踪视图实际读取的数据依赖，帮助确定哪些内容需要失效。

SwiftUI 27 对 `State` 的宏化和惰性初始化改进，说明其语言表达和初始化成本仍在演进；这不意味着状态所有权、视图身份或更新语义可以被忽略。GlassUI 应实现适合其语言与运行时的机制，而不是照搬 `@State` 语法。

### Environment

SwiftUI 的 `EnvironmentValues` 展示了上下文向视图层级传递的机制。GlassUI 应采用类型明确、可继承、可局部覆盖的 Environment；Theme 只是环境中的一部分，而不是 Environment 的同义词。

### Layout

SwiftUI `Layout` 协议体现了测量与放置分离的布局模型，并支持自定义布局和缓存。GlassUI 应借鉴布局提议、子项测量、尺寸决议、位置分配、对齐和布局缓存等机制，而不必复刻 SwiftUI API。

### Transaction 与 Animation

一次状态更新可以携带动画上下文。GlassUI 应把动画与状态更新事务联系起来，统一处理动画参数、禁用动画、动画中断、完成通知及帧调度。不得让每个组件各自创建互不协调的动画调度系统。

### Styles 与层级前景

SwiftUI 的 `ShapeStyle`、`HierarchicalShapeStyle` 和控件 Style 展示了语义样式与组件行为的分离。`primary`、`secondary`、`tertiary`、`quaternary`、`quinary` 是当前内容样式的层级表达，不是永远固定的灰色色值。

### Material 与 Liquid Glass

SwiftUI 的标准 `Material` 与 `Glass` 是不同概念，必须分开理解（详见第九章）。

### 系统能力的演进

WWDC26 展示的 2027 系统版 SwiftUI 更新包括 Liquid Glass 外观与交互适配、文档 API、工具栏自适应、更多容器中的内容重排、对任意视图扩展 swipe actions、基于绑定的呈现模式，以及 `AsyncImage` 缓存和 `State` 初始化改进。

这些更新说明成熟 UI Framework 不只是绘图 API，还需持续整合系统的交互、窗口、文档、数据与性能能力。GlassUI 应评估哪些能力符合自身定位，而不是为了追齐 API 数量而全部实现。

## 3.3 不得产生的 SwiftUI 误解

- 不得把 SwiftUI 描述为“每次状态变化都完整销毁并重建所有视图”。
- 不得把 `State`、`Binding`、`Observable` 和 `Environment` 混成一个全局状态容器。
- 不得把 `Material` 与 `Glass` 当作同一枚举。
- 不得把 `GlassEffectContainer` 简化为普通 VStack；它具有玻璃形状组合、融合及过渡意义。
- 不得把 SwiftUI 的公开 API 与系统内部实现细节混为一谈。
- 不得把 GlassUI 自有的 `glass_clarity` 等项目参数称为 SwiftUI 的公开 API。
- 不得假定 SwiftUI 在所有 Apple 平台和 OS 版本上都具有完全相同的 API 可用性。

---

# 四、GlassUI 逻辑总体架构

以下是长期逻辑职责图，不要求每一层独立成为 crate、Gradle module、Swift package 或进程。

```text
GlassUI
│
├── Application & Platform Host
│   ├── App / Scene / Window
│   ├── Application Lifecycle
│   └── Window & Native Host Integration
│
├── Declarative API
│   ├── Element / View Description
│   ├── Component Composition
│   ├── Custom Components
│   └── Modifiers & Builders
│
├── Runtime Core
│   ├── Identity & Reconciliation
│   ├── State / Binding
│   ├── Observation
│   ├── Environment
│   ├── Lifecycle
│   ├── Transaction
│   └── Update Scheduler
│
├── Layout & Geometry
│   ├── Proposal / Measurement
│   ├── Placement & Alignment
│   ├── Geometry & Coordinate Spaces
│   ├── Layout Cache
│   ├── Custom Layout
│   └── Virtualized Collections
│
├── Interaction & Input
│   ├── Event Routing & Hit Testing
│   ├── Gestures & Pointer
│   ├── Focus & Keyboard
│   ├── Text Input / IME
│   └── Drag & Drop
│
├── Presentation System
│   ├── Menu / Popover
│   ├── Sheet / Modal / Alert
│   ├── Toast / Tooltip
│   └── Presentation Lifecycle
│
├── Semantics & Accessibility
│   ├── Semantic Tree
│   ├── Roles / Labels / Values / States
│   ├── Accessible Actions
│   └── Native Accessibility Bridges
│
├── Appearance System
│   ├── Theme & Design Tokens
│   ├── Semantic Colors
│   ├── Accent / Tint
│   ├── Typography / Spacing / Shapes
│   └── Component Styles
│
├── Material & Rendering
│   ├── Standard Materials
│   ├── Liquid Glass Effects
│   ├── Surface Roles & Composition
│   ├── Render Representation
│   ├── Compositor
│   └── GPU / Native Rendering Backend
│
└── Platform Adapters (贯穿上述各层)
    ├── Windows
    ├── Android
    └── Apple / SwiftUI Mapping
```

## 4.1 关键职责边界

- Declarative API 负责描述结构和意图，不负责具体 GPU 资源管理。
- Runtime 负责身份、状态、依赖、生命周期和更新协调，不负责独立发明每个控件的状态机。
- Layout 负责测量、几何和放置，不承担输入事件分发。
- Interaction 负责输入路由、焦点和命中，不决定组件的语义颜色。
- Presentation 负责浮层呈现、锚定、模态、焦点约束和关闭生命周期。
- Appearance 负责主题、语义颜色和组件样式解析。
- Material & Rendering 负责材质合成和具体绘制，不决定业务语义。
- Accessibility 负责语义树及其原生映射，与 Interaction 协作但不与之混为一体。
- Platform Adapter 是双向边界：既将系统事件与能力引入框架，也将框架能力暴露给操作系统。
- Shared Business Backend 属于应用架构，不属于 GlassUI Framework 核心。

## 4.2 不强制使用物理分层

以上是逻辑分层，不代表必须拆成同名模块。只要职责、依赖方向和测试边界清晰，允许多个逻辑层位于同一 crate 或 module，也允许一个逻辑层由多个平台模块实现。

---

# 五、Declarative API 与组件扩展

## 5.1 组件模型

组件应能通过声明式结构组合，支持：

- 条件内容与动态集合。
- 自定义组件与可复用容器。
- 修饰器链和有序修饰器组合。
- 内容插槽或等效的组合机制。
- 自定义绘制内容。
- 自定义布局与交互扩展。
- 自定义无障碍语义。
- 必要时托管原生控件。

具体 API 应自然适配平台语言，不要求 Windows Rust、Android Kotlin 和 Apple Swift 使用相同语法。

## 5.2 修饰器语义

修饰器必须有明确且可测试的组合顺序。需要区分会影响布局尺寸的修饰器、只影响绘制的修饰器、影响交互的修饰器和改变环境的修饰器。

例如，背景、边框、透明度、偏移、裁剪、命中测试、可访问性和环境覆盖，不应因为 API 外观相似就被当成同一类操作。

## 5.3 底层扩展

高级开发者可以扩展绘制、布局、命中区域、交互、语义和原生宿主。扩展接口必须明确：

- 生命周期和资源所有权。
- 坐标系与 DPI 单位。
- 线程与调度约束。
- 是否参与布局、命中、焦点和无障碍。
- 平台支持情况。
- 失败与降级路径。

---

# 六、Runtime、状态与身份

Runtime 是声明式 UI 的核心，但必须保持职责可控。

## 6.1 三类表示必须区分

长期架构应在概念上区分：

1. **Declarative Description**：应用每次求值产生的声明式描述。
2. **Runtime Nodes**：保存身份、状态、订阅、焦点、交互与生命周期的运行时节点。
3. **Layout / Render Representation**：测量结果、几何、裁剪、变换、合成和绘制所需的数据。

它们不一定必须是三棵完全独立的对象树，但不能把所有职责无边界地塞进一个 Node 结构。

## 6.2 Identity 与 Reconciliation

必须定义稳定身份规则：

- 有稳定身份的节点在合理更新后保留其适用状态。
- 身份改变时，相关局部状态可以按契约重置。
- 动态集合应使用稳定数据身份，而不是只依赖数组索引。
- Key 在其父级或集合作用域内必须唯一。
- 插入、删除、排序和条件分支不能导致无关节点状态串位。
- 重建描述与销毁运行时节点必须是不同概念。

当前 `glass-view` 已有基于路径与显式 key 的节点协调和 NodeState 复用，这是应继续完善的基础，不应无故替换。

## 6.3 状态所有权

必须明确以下不同的数据来源：

| 机制 | 主要职责 |
|---|---|
| Local State | 由组件或特定所有者拥有的局部可变状态 |
| Binding | 在组件之间读写外部所有者持有的状态 |
| Observable Model | 由模型提供的数据及属性观察 |
| Environment | 向子树传递上下文和依赖 |
| Persistent Data | 生命周期超出当前视图或进程的持久化数据 |
| Async Task State | 异步任务状态、取消、结果和错误 |

不得把所有数据强制塞进一个全局 State 容器，也不得让多个层同时拥有同一份事实来源。

## 6.4 Observation 与更新调度

长期可以支持按实际读取依赖进行失效。观察机制应明确：

- 哪些属性被读取并建立依赖。
- 属性变化如何使依赖节点失效。
- 多次更新如何合并。
- 更新如何安排在合理的 UI 调度周期。
- 布局失效和绘制失效如何区分。

不要求立即建立极其复杂的细粒度响应式图。优先保证状态更新正确、可预测和可测试，再通过 profiling 决定是否优化。

## 6.5 Environment

Environment 是 Runtime 的上下文传递机制，不等同于 Theme。

建议包含以下类型的值：

- Theme / Appearance。
- Color Scheme。
- Tint。
- Typography / Dynamic Type。
- Accessibility Preferences。
- Layout Direction。
- Locale。
- Platform Capabilities。
- Window Activity / Window Context。
- Shared Dependencies。

子节点默认继承父环境；局部覆盖必须有明确作用域，不得污染兄弟节点或全局配置。

## 6.6 Lifecycle 与 Async Tasks

节点进入、更新、离开及应用/窗口生命周期必须有明确语义。异步任务应支持取消、重复触发策略、结果交付和错误处理；节点离开或身份改变时，应按契约取消不再需要的工作。

## 6.7 Transaction 与 Scheduler

一次状态变更可以携带更新事务。Transaction 负责表达本轮更新的上下文，例如动画参数、动画禁用、更新原因或完成回调；Scheduler 负责安排求值、协调、布局、动画推进和帧请求。

不得由组件各自维护一套彼此冲突的全局帧调度。

## 6.8 线程模型

UI Runtime 必须有明确线程归属。UI 状态默认在 UI 线程或其等效执行器上修改；后台任务通过明确的消息、调度或线程安全数据入口与 UI 层交互。

对当前基于 `Rc<RefCell<T>>` 的实现，应先保持其单线程语义与所有权边界。只有存在实际需求时才引入跨线程共享状态，不得为了“通用”而把所有状态改成锁或原子类型。

---

# 七、布局与几何系统

布局系统不能只是有限的 VStack、HStack、ZStack 和 Grid 集合。长期应形成统一的测量与放置协议。

## 7.1 基本布局模型

```text
Parent Layout Proposal
        │
        ▼
Child Measurement
        │
        ▼
Size Resolution
        │
        ▼
Alignment Resolution
        │
        ▼
Child Placement
        │
        ▼
Final Geometry
```

协议需要处理：

- 父级提供的可用空间或尺寸提议。
- 子项理想尺寸及最小/最大约束。
- 主轴、交叉轴和弹性空间分配。
- 对齐指南和基线。
- 内容换行与内容优先尺寸。
- 滚动视口和裁剪。
- 布局缓存与失效。
- 文本和图像等资源的测量。

## 7.2 自定义布局

高级开发者应该能够实现符合统一契约的自定义布局。自定义布局至少要遵循测量、位置分配、对齐、缓存和失效规则；不得每个布局容器自行发明互不兼容的测量语义。

不要求 API 直接仿照 SwiftUI `Layout` 协议。

## 7.3 Geometry 与坐标空间

Geometry 不只是布局内部数据。它还服务于命中测试、动画、锚点定位、Popover、拖放、裁剪、滚动和视觉效果。

必须明确：

- 局部坐标、父级坐标、窗口坐标和屏幕坐标。
- DPI / density 缩放规则。
- Transform 的组合顺序。
- 裁剪链和可见区域。
- 几何信息与动画中视觉矩形的关系。

## 7.4 动态集合与虚拟化

必须区分：

- **动态集合**：根据数据生成和更新子项。
- **稳定身份集合**：数据插入、删除、移动后仍正确保留状态。
- **虚拟化集合**：只创建或维护视口及预加载范围内所需的节点。
- **可重排集合**：支持拖动排序及正确协调状态。

普通 `for_each` 或 ScrollView 不代表已经具备虚拟化。虚拟化必须有清晰的生命周期、缓存、滚动位置和身份语义，并通过大型数据集测试验证。

---

# 八、Interaction、Focus、Text Input 与 Presentation

## 8.1 统一交互模型

点击、双击、悬停、长按、滚轮、键盘、触控、拖放、焦点、快捷键、选择和多选应遵循统一事件路由原则。

不同组件可以有不同的交互语义，但不能各自重复实现互不兼容的焦点、按压反馈和事件传播机制。

## 8.2 Hit Testing 与 Event Routing

命中测试应考虑绘制顺序、裁剪、变换、可见性、禁用状态、命中区域及浮层层级。事件路由应定义捕获、目标、冒泡或等效传播方式，并允许组件明确消费事件。

视觉透明、不可见、禁用和不可命中是不同状态，不应简单合并。

## 8.3 Focus 与 Keyboard

焦点系统应负责：

- 焦点顺序和焦点组。
- Tab / Shift+Tab 遍历。
- 方向键导航。
- Space / Enter 激活。
- Escape 关闭或取消。
- 焦点进入与恢复。
- 模态呈现下的焦点约束。
- 快捷键优先级和冲突规则。

## 8.4 Text Input 与 IME

文本输入必须作为正式系统能力。Windows 尤其需要明确 IMM32 / TSF 等平台输入服务接入边界；其他平台使用各自原生输入法机制。

至少考虑：

- 文本编辑状态、光标和选区。
- 组合输入与 Preedit。
- 候选窗口定位。
- 键盘布局和输入事件。
- 文本测量、命中和横向滚动。
- Clipboard、撤销和重做。
- 多行编辑、无障碍文本信息。

不能把 Keyboard API 视为已经完成 Text Input / IME。

## 8.5 Presentation System

Menu、Popover、Sheet、Alert、Modal、Toast 和 Tooltip 应有统一的呈现模型，至少明确：

- 呈现状态和生命周期。
- 锚点、位置和屏幕边界处理。
- 模态与非模态行为。
- 背景遮罩与外部点击行为。
- 焦点捕获和关闭后的焦点恢复。
- Escape、键盘导航和无障碍语义。
- 层级、动画和平台原生映射。

不应让每种浮层完全独立实现一套互不相通的状态管理。

---

# 九、Appearance：Theme、Semantic Color、Accent 与 Tint

颜色系统是 GlassUI 设计系统的核心能力之一。目标不是建立更多颜色常量，而是使颜色有明确语义，并能根据主题、平台、表面和状态进行合理解析。

## 9.1 Theme 与 Environment 的边界

- **Theme**：应用或产品采用的设计配置，包括 Token、品牌色、字体、形状、间距和组件样式默认值。
- **Environment**：当前视图树所在环境的上下文，可继承、局部覆盖，包括 Theme、Color Scheme、Tint、辅助功能偏好、方向、平台能力和窗口状态等。

Theme 可以作为 Environment 的一部分，但 Theme 不是整个 Environment。

## 9.2 Semantic Color Roles

建议建立以下语义角色体系。它们是逻辑角色，不要求每个名称都对应独立固定色值。

### A. Foreground Roles

用于文字、图标和其他前景内容：

- Primary
- Secondary
- Tertiary
- Quaternary
- （需要时）Quinary

层级表达相对视觉权重，不是固定灰色色板。实现可以参考 SwiftUI Hierarchical Shape Style 的思想：根据当前内容前景样式派生层级。

Placeholder、Link、Selection、Disabled 等概念不应无条件塞入前景层级。它们属于交互语义或组件状态，应由对应样式结合上下文解析。

### B. Surface Roles

用于窗口、内容区域和不同表面层级：

- Canvas
- Surface
- SecondarySurface
- ElevatedSurface
- InsetSurface
- GroupedSurface

表面之间不一定必须使用不同色值，也可以通过亮度、材质、边界、阴影或空间关系区分。

### C. Control Fill Roles

用于按钮、输入控件和选择背景：

- PrimaryFill
- SecondaryFill
- SubtleFill
- SelectionFill

### D. Border & Separator Roles

- Separator
- SubtleBorder
- StrongBorder
- FocusIndicator

焦点指示必须满足足够可见性，不应仅依赖细微色差。

### E. Accent Roles

- Accent
- AccentForeground
- AccentContainer
- AccentContainerForeground

用于合适的主要操作、选中状态和交互强调。

### F. Status Roles

- Success
- Warning
- Danger
- Information

状态颜色不得成为表达状态的唯一方式；还应通过文本、图标、形状或其他可识别线索表达。

### G. Component Interaction States

Hovered、Pressed、Focused、Selected、Disabled 等应由组件样式根据状态生成表现，而不是全部被建成全局语义颜色。

## 9.3 Accent 与 Tint 的职责

必须区分：

- **Accent Policy**：应用强调色来源策略。
- **Resolved Accent**：按策略解析后的应用强调色。
- **Tint Environment**：在当前视图作用域内传递的强调色上下文。
- **Local Tint Override**：局部子树的 Tint 覆盖。
- **Component Style**：决定组件是否消费 Tint，以及以何种方式使用。

建议支持：

```text
AccentPolicy
 ├── FollowPlatform
 ├── AppDefined(color)
 └── UserSelected(color)
```

具体默认值必须由项目兼容性策略决定，不得未经迁移评估就改变当前应用行为。

局部 Tint 优先级和继承规则必须确定且可预测。局部 Tint 不得改变组件语义：Danger 操作仍然是危险操作；普通文本不会因应用 Accent 而全部染色；只有适合消费 Tint 的控件样式才使用它。

## 9.4 Component Style Resolver

组件样式不应只是固定颜色集合。样式解析应综合：

- 组件语义（Prominent、Secondary、Plain、Bordered、Destructive 等）。
- 当前 Theme。
- 当前 Environment。
- Tint / Accent。
- Surface Role。
- 交互状态。
- 平台能力和平台规范。
- Color Scheme。
- 对比度及透明度等辅助功能偏好。

同一组件语义可以在不同平台具有合理视觉差异，但交互和语义契约应一致。

## 9.5 Color Environment

颜色解析可能使用以下环境信息：

- Color Scheme（Light / Dark / System）。
- Contrast Preference。
- Accent Policy / Tint。
- Surface Context。
- Transparency Preference。
- Platform。
- Window Activity。
- Show Borders 或平台等效边界显示偏好。
- Typography / Dynamic Type 相关上下文（影响整体可读性策略）。

组件状态应作为 Component Style Resolver 的输入，不应与应用级 Color Environment 混为一谈。

## 9.6 颜色解析流程

```text
Base Palette / Brand Colors
          │
          ▼
Semantic Color Roles
          │
          ▼
Theme + Environment Resolution
          │
          ▼
Component Style Resolution
          │
          ▼
Surface / Material Composition
          │
          ▼
Contrast & Accessibility Evaluation
          │
          ▼
Final Rendered Appearance
```

对比度评估必须考虑实际合成背景。对变化复杂的透明背景，可以使用受控的自适应前景策略；普通文本不应因为背景内容轻微变化就频繁黑白翻转。

## 9.7 固定颜色仍然允许

品牌标识、插画、用户图片、数据可视化系列和具有固定语义的专用视觉资产可以使用明确颜色。

普通 UI 组件默认应使用语义颜色，避免组件中散落大量重复 Hex 值。

## 9.8 动态对比度是补充机制，不是颜色系统替代品

背景采样、自动前景、滞回和防闪烁机制可以用于真实透明、变化复杂的玻璃表面，但不应替代普通内容的语义颜色体系。

动态采样必须避免自采样，明确采样域、合成顺序和更新频率，并提供稳定回退。高对比度和降低透明度偏好优先于视觉效果。

---

# 十、Material 与 Liquid Glass：严格区分不同抽象

材质与颜色是不同系统。颜色表达内容和表面语义；材质表达背景处理、光学表现和表面合成方式。材质可以接受可选 Tint，但 Tint 不能成为所有材质的固定固有颜色。

## 10.1 必须区分四个维度

### A. Standard Material

标准材质用于背景模糊、透明度及适应环境的内容表现。可以有不同厚度或强度等级。Apple SwiftUI 的 `Material`（如 ultraThin、thin、regular、thick、ultraThick、bar）属于这一概念体系。

### B. Liquid Glass Effect

Liquid Glass 是另一套效果配置。Apple SwiftUI 的 `Glass` 提供 `regular`、`clear`、`identity` 等变体，并可通过 `interactive`、`tint` 等配置方法调整效果。

`interactive` 和 `tint` 是配置能力，不应被误列为与 `regular`、`clear` 同级的材质类型。

### C. Surface Role

表面角色表达用途或所在位置，例如：

- Chrome
- Sidebar
- Toolbar
- ContextMenu
- Popover
- Modal
- Toast
- Inspector
- TabBar
- Input

Surface Role 可以影响材质选择和参数，但不应承担文字颜色、控件状态或业务语义。

### D. Material Backend

平台具体如何完成效果：

- Windows：按实际实现能力使用 D3D11、Direct2D、HLSL、DirectComposition 及受支持的背景采样路径。
- Android：按实际实现能力使用 Compose、AGSL、RenderEffect 或其他原生图形机制。
- macOS：优先使用原生 SwiftUI / 系统材质能力。

平台后端不得被误当成跨平台设计语义。

## 10.2 Liquid Glass 的使用原则

Liquid Glass 应主要服务于功能层，例如导航栏、工具栏、侧边栏、菜单、弹层和悬浮操作元素。

正文、列表、设置内容和嵌入式卡片应优先保证清晰、稳定和可读，通常采用实体表面或标准材质。内容层内的特定交互控件可以在适当状态下使用玻璃效果，但不意味着所有内容都应玻璃化。

玻璃效果应有明确视觉目的，避免过度使用、过度着色或让背景干扰内容。

## 10.3 Glass Group / Container

应评估统一的玻璃容器能力，用于组合多个玻璃形状、协调融合边界、过渡和合成，并减少彼此孤立的重复处理。

Apple 的 `GlassEffectContainer` 是重要参考：它能够组合多个 Liquid Glass 形状，使形状在空间接近时融合，并支持过渡中的形状变化。GlassUI 可以借鉴其能力目标，但不必复制 API。

## 10.4 背景采样边界

必须明确区分三类背景：

1. GlassUI 能控制的当前窗口内部绘制内容。
2. 同一进程内的其他窗口或渲染表面。
3. 当前应用窗口之外的操作系统桌面或其他进程内容。

三者的采样权限、性能、时延、窗口合成限制和平台政策并不相同。不得承诺所有平台都能实时采样任意桌面内容。

任何依赖屏幕捕获或外部窗口采样的方案，都必须说明刷新机制、延迟、资源成本、隐私边界、失效条件和回退方式。

## 10.5 Optical Composition

真正的材质组合不只是 Blur。长期需要有清晰概念来处理：

- Backdrop Sampling Domain。
- Blur / Saturation / Transparency。
- Refraction / Distortion。
- Highlight / Edge Response。
- Shape / Clipping。
- Shadow。
- Tint。
- Surface Composition Order。
- 多个玻璃形状之间的融合关系。
- 动画过程中的连续性。

这些是效果能力维度，不要求每个平台全部支持，也不要求业务开发者暴露所有底层参数。

## 10.6 GlassClarity 的准确定位

`glass_clarity` / `clarity` 是 GlassUI 自身定义的产品外观参数，用于在其材质实现范围内控制整体玻璃清晰程度。它可以参考 Apple 系统对 Liquid Glass 外观偏好的调整方式，但不是 SwiftUI 提供的 `glassClarity` 公开 API。

macOS 原生映射应优先让 SwiftUI 遵循系统 Liquid Glass 设置；Windows 和 Android 可以在自身材质系统内实现 GlassUI 的清晰度参数。不得声称三者使用完全相同的底层控制机制。

## 10.7 无障碍回退

当用户启用降低透明度、提高对比度、显示边界等辅助功能时，GlassUI 必须提供稳定回退：实体表面、清晰层级、可见边界、状态提示和足够对比度。

必须区分：

- GlassUI 的视觉清晰度偏好。
- 系统的 Reduce Transparency 等辅助功能要求。

它们不是同一个设置，辅助功能要求具有更高优先级。

---

# 十一、Animation 与 Motion

动画是跨层机制，不应被孤立在单个组件内部。

长期能力包括：

- Spring、Ease 等动画曲线。
- 状态驱动动画。
- Transition。
- Animation Transaction。
- 动画组合和延迟。
- 中断、反向和目标更新。
- 布局变化动画。
- 关联视图几何过渡。
- Glass Shape 过渡。
- 交互反馈。
- 动画完成回调。
- 尊重减少动态效果等辅助功能偏好。

必须明确状态目标值、当前插值值、动画调度、帧请求和完成生命周期的所有权。Runtime 负责将状态变化与事务协调；Animation System 负责曲线、插值和动画推进；组件表达目标与语义。

不允许 Runtime、渲染层和每个控件同时各自维护互相冲突的动画时钟或动画状态。

---

# 十二、Semantics 与 Accessibility

无障碍必须是正式架构能力，而不是组件开发完成后的附加任务。

## 12.1 统一语义节点

建议所有重要 UI 内容能够表达：

```text
SemanticNode
 ├── Role
 ├── Label
 ├── Value
 ├── Hint
 ├── State
 ├── Actions
 ├── Focusability
 ├── Parent / Children
 └── Geometry
```

不要求每个视觉节点都变成独立无障碍节点。系统可以支持语义合并、隐藏、代理、自定义动作和原生控件语义映射，但必须有统一规则。

## 12.2 交互与无障碍的边界

Interaction System 负责事件、焦点、键盘、命中测试和输入分发。

Accessibility System 负责语义树、角色、名称、值、状态、可访问操作和原生无障碍接口。

两者需要互通，但职责不能混为一谈。

## 12.3 特殊绘制宿主的要求

任何具有明确交互意义的特殊绘制宿主或平台组件，都必须明确其焦点、命中、键盘、无障碍和自动化测试策略。

不得因为某个组件绕过普通 Element 树绘制，就默认它可以缺少无障碍语义。

## 12.4 平台映射

- Windows：UI Automation。
- Android：Compose Semantics、TalkBack 及平台无障碍服务。
- macOS：优先采用 SwiftUI 和系统无障碍机制。

每个平台的实现状态必须单独标记，不得把某个平台的部分支持描述成所有平台都已完成。

---

# 十三、平台集成与跨平台架构

## 13.1 不同平台采用各自合适的技术

### Windows

当前主线是纯 Rust 原生 UI 与图形实现。根据模块职责使用 Win32、D3D11、Direct2D、DirectWrite、DirectComposition、HLSL 等适合的系统能力，并持续完善窗口、输入、IME、剪贴板、文件对话框、拖放、快捷键、UI Automation 和必要的原生控件宿主。

### Android

使用 Kotlin / Kotlin Multiplatform、Compose 及 Android 原生能力。根据实际需求使用 AGSL、RenderEffect 等图形机制，并集成 Activity 生命周期、权限、输入、焦点、TalkBack 和原生互操作。

### macOS

优先使用原生 SwiftUI 及系统能力。GlassUI 的任务是提供设计契约、组件语义映射和品牌规则，不需要为了 Runtime 统一重新实现 Apple 已经成熟的框架。

## 13.2 设计统一性

尽可能统一：

- 语义颜色和 Accent Policy。
- 字体层级。
- 间距与形状 Token。
- 组件语义和状态定义。
- 布局意图。
- 动画意图。
- 材质角色和设计原则。
- 无障碍预期行为。
- 主题变量与品牌规则。

## 13.3 平台原生性

允许各平台在以下方面存在合理差异：

- 窗口结构与生命周期。
- 菜单、工具栏和导航形态。
- 原生输入方式与系统服务。
- 平台控件互操作。
- 材质和光学效果实现。
- 系统动画与呈现。
- 无障碍桥接。

同一语义组件不要求逐像素复制其他平台外观，但必须尽量维持相同的核心行为和设计意图。

## 13.4 Platform Capability Matrix

每项平台能力必须分别记录支持状态：

- Implemented：已在该平台实际实现并有验证。
- Partial：存在实现，但有已知限制。
- Planned：长期计划，当前未实现。
- Unsupported：当前平台不支持或项目明确不提供。
- Native：由平台原生框架提供，GlassUI 负责映射或集成。
- Mapped：存在设计语义映射，但不代表 GlassUI 自己实现了底层能力。

不得仅用一个全局 Implemented 标记表示三个平台都已支持。

## 13.5 Design Contract

GlassUI 应逐步建立平台无关、版本化的 Design Contract，作为多平台设计规则的权威定义。

建议包含：

```text
GlassUI Design Contract
 ├── Schema Version
 ├── Design Tokens
 │    ├── Colors
 │    ├── Typography
 │    ├── Spacing
 │    ├── Shapes
 │    └── Materials
 ├── Semantic Components
 ├── Component States
 ├── Interaction Contracts
 ├── Motion Intent
 ├── Accessibility Contracts
 └── Platform Mappings
```

具体文件格式可以是代码、JSON、YAML 或生成式配置，不在愿景中强制规定。关键是拥有唯一、明确且可版本化的权威来源。

当前项目已经有共享 Token、Android 同步脚本及主题契约等基础。长期应避免让设计规范的身份永久依附于某一平台的实现源码。生成到各平台的文件应标记生成来源，不应被人工无差别修改。

Design Contract 必须具有版本、兼容策略、弃用规则和平台差异说明。

## 13.6 Shared Backend 的边界

业务后端不属于 GlassUI 核心。

应用可以共享数据模型、API 契约、同步逻辑和业务服务，但 UI Framework 不应依赖具体业务后端，设计规范也不应耦合业务 API。

前端设计契约、平台 UI Runtime 与共享业务服务必须保持清晰边界。

---

# 十四、资源、渲染与性能

长期框架需要明确字体、图片、符号、异步资源、缓存、生命周期和释放策略。

渲染架构应区分：

- 声明式节点和绘制描述。
- 布局与视觉几何。
- Render Representation。
- 资源管理。
- Compositor / 合成。
- 平台 GPU Backend。

组件不应直接拥有全局 GPU 资源生命周期。平台渲染器应负责资源创建、缓存、设备丢失恢复、释放以及必要的帧同步。

性能目标必须通过测量验证。重点关注：

- 大规模视图树。
- 列表与滚动。
- 文本测量与输入。
- 玻璃背景采样和合成成本。
- GPU / CPU 负载。
- 内存分配和资源缓存。
- 高 DPI 和多显示器。
- 窗口缩放与活动状态。

没有性能数据时，不得为了理论优化增加难以维护的运行时复杂度。

---

# 十五、测试、诊断与开发体验

测试与诊断是架构的一部分，应贯穿所有阶段。

长期应提供：

- Runtime 状态和 Identity 测试。
- Keyed diff 与集合排序测试。
- Layout 测量、尺寸和几何测试。
- 命中测试和事件路由测试。
- 焦点、键盘和 IME 测试。
- Presentation 行为测试。
- Theme / Color Resolver 单元测试。
- Material 合成与降级测试。
- 无障碍语义树测试。
- 多 DPI、窗口缩放和多显示器测试。
- 视觉快照与跨平台回归测试。
- 性能 profiling 与资源生命周期测试。

尽可能将几何、颜色解析、状态迁移和语义构建设计为可在不启动 GPU 窗口的情况下测试的纯逻辑。

开发体验还应逐步包含 Preview / Test Host、可复现的示例、清晰的诊断输出和完整文档。它们不必一次性实现，但不应被忽略。

---

# 十六、当前实现事实与状态管理

本章是对制定本文件时公开仓库基线的说明，不是永久事实。每次 AI 开发都必须重新检查当前源码和测试。

## 16.1 当前可确认的基础

根据仓库 README、`GLASSUI_DECLARATIVE.md`、`GLASSUI_WINDOWS_API.md`、`GLASSUI_SWIFTUI27.md` 及相关实现：

### Windows

- 已有 Rust 原生图形模块及底层立即模式绘制组件。
- 已有 `glass-view` retained 声明式视图层。
- 当前文档记录了 State / Binding、函数式组件组合、基于路径与显式 key 的 reconciliation、NodeState 复用、测量与放置、视觉变换、命中测试、事件分发、焦点、文本输入 / IME、动画及 Win32 宿主等能力。
- 已有多个基础布局、控件、浮层和窗口壳体能力。
- 已有自动化测试覆盖部分状态、身份、交互、布局、焦点和输入行为。

上述描述只代表仓库文档和代码中可确认的基础，不代表完整实现了 SwiftUI 的所有能力。

### Android

- 已有 Kotlin / KMP 与 Compose 声明式模块。
- 已有材质、模糊、玻璃组件、形状和图标等模块。
- 已有跨平台 Token 和主题映射基础。
- 具体 Shader、Blur 和 Backdrop 路径必须以当前源码及构建测试为准。若 README、映射文档和实际代码描述不一致，应先核实并统一，不得自行假定某条路径仍然有效。

### macOS

- 当前长期策略是使用原生 SwiftUI 映射 GlassUI Design Contract。
- 不得把设计映射、文档示例或 API 对照误报为仓库已经提供完整 macOS Runtime。

## 16.2 不应默认已经实现的目标能力

以下能力在没有当前源码、测试和平台验证之前，必须标记为 Planned 或 Partial，而不能根据愿景推定为 Implemented：

- 完整 Observation 依赖追踪系统。
- 通用自定义 Layout 协议和完整布局缓存体系。
- 通用虚拟化集合。
- 完整的 Presentation 统一抽象。
- 完整跨平台语义树与无障碍桥接。
- 所有特殊绘制宿主均具备完整焦点和无障碍暴露。
- 完整资源管理与设备丢失恢复。
- 跨平台统一的 Liquid Glass 背景采样能力。
- 所有平台的多窗口、IME 和系统集成完全等价。

不能把基础功能存在、示例可运行或某个平台已实现，推导成所有平台都已完整支持。

## 16.3 事实核对原则

当公开文档、Skill、源码和测试互相不一致时：

1. 找到当前源码中的实际实现入口。
2. 检查对应平台的构建和可执行测试。
3. 确认公开 API 和已知限制。
4. 更新不准确的文档和 Skill。
5. 再决定是否需要架构调整。

README、Skill、API 契约和愿景文件不能长期互相矛盾。

---

# 十七、AI 辅助开发的强制规则

GlassUI 会长期使用 AI 协助开发，因此本章是架构宪章的重要组成部分。

## 17.1 每次开发前必须完成

AI 应当：

1. 阅读本文件及相关项目 Skill。
2. 检查相关模块的当前源码和公开 API。
3. 检查现有测试、示例和已知限制。
4. 确认需求属于哪个架构职责层。
5. 判断现有机制是否可以复用或扩展。
6. 确认涉及哪些平台及其能力差异。
7. 确认是否影响公开 API、Token、主题契约或既有应用。

## 17.2 技术事实的优先级

当资料发生冲突时，应按以下顺序核实：

1. 当前源码与可执行测试：判断实际实现了什么。
2. 当前公开 API 契约：判断外部应该如何使用。
3. 当前项目 Skill 与开发规范：判断具体开发约束。
4. 本长期愿景：判断目标方向和职责边界。
5. Apple 官方文档及平台官方资料：判断平台 API、设计思想和原生行为。

这不是说代码可以自动推翻设计原则；而是说，**当前能力事实不能由愿景或文档想象出来**。若源码违背长期原则，应提出渐进修正方案，而不是假称源码已经符合目标。

## 17.3 禁止虚构当前 API

文档中的示意代码只用于表达目标风格，不代表当前 API。AI 必须先确认类型、方法、模块路径和平台支持，再生成实际代码。

不得为了模仿 SwiftUI 的命名而创建不适合 Rust 或 Kotlin 的 API；不得为单个组件绕过 Runtime、Theme Resolver、布局或无障碍体系。

## 17.4 禁止不必要重构

- 优先复用现有基础组件和运行时机制。
- 一个组件不应重复实现多个模块已经存在的通用逻辑。
- 不得没有性能数据就进行大规模优化或重写。
- 不得以架构图整齐或 API 名称相似作为重构理由。
- 新抽象必须解决真实重复、扩展或正确性问题。
- 破坏性 API 变化必须提供迁移方案并评估已有应用。

## 17.5 每项功能必须记录实现状态

每项能力至少记录：

- 功能名称与职责。
- 平台（Windows / Android / macOS）。
- 状态（Implemented / Partial / Planned / Unsupported / Native / Mapped）。
- 当前限制。
- 对应源码、公开 API 和测试。
- 是否有兼容性或性能约束。

## 17.6 审美要求

当任务涉及视觉优化时，AI 应主动进行整体设计判断，而不是逐控件机械套用 Liquid Glass。应综合考虑：

- 视觉比例与留白。
- 信息层级与阅读顺序。
- 颜色、表面和边界关系。
- 组件语义与状态。
- 材质使用的克制程度。
- 动画和交互反馈。
- 平台习惯与可访问性。

视觉目标是现代、清晰、连贯、有层级，而不是“越透明、越模糊、越像玻璃越好”。

---

# 十八、长期实施路线

以下阶段描述演进顺序，不是要求一次性完成的项目计划。测试、兼容性、性能和无障碍应贯穿所有阶段。

## 阶段 0：架构事实与文档基线

- 对齐 README、API 契约、Skill 和各平台文档。
- 核对实际源码与测试状态。
- 建立 Platform Capability Matrix。
- 明确公开 API 与目标 API 的区别。
- 记录已知限制和不一致项。

## 阶段 1：统一 Appearance 与 Design Contract

- Semantic Color Roles。
- Theme 与 Environment 分离。
- Accent Policy / Tint 继承规则。
- Component Style Resolver。
- Standard Material 与 Liquid Glass 抽象分离。
- 颜色对比和辅助功能回退。
- 版本化 Design Contract。
- 跨平台 Token 生成与校验。

优先统一语义和规则，再逐步迁移组件；不要求一次性重写所有控件。

## 阶段 2：Runtime 成熟化

- Identity 与 Key 语义。
- State / Binding 所有权。
- Observation（按实际需求逐步加入）。
- Environment 机制。
- Lifecycle 与 Async Task。
- Transaction 与统一更新调度。
- 统一动画所有权。

保留已有有效的视图树和 keyed reconciliation，不进行没有必要的大规模推翻。

## 阶段 3：Layout 与 Geometry

- 统一测量和放置协议。
- 对齐、尺寸提议和布局缓存。
- 自定义布局扩展。
- Geometry 与坐标空间。
- 自适应窗口布局。
- 虚拟化集合。
- 复杂滚动与大数据集优化。

## 阶段 4：Presentation、Interaction 与系统集成

- 焦点和快捷键一致性。
- 文本输入与 IME。
- Presentation 生命周期。
- 原生控件互操作。
- UI Automation / Compose Semantics。
- 多窗口与系统服务。
- 平台能力差异和降级机制。

无障碍语义应从阶段 1 起持续参与，而不是等到本阶段才开始设计。

## 阶段 5：成熟度建设

- 渲染性能与资源生命周期。
- GPU 设备丢失与恢复。
- 高 DPI、多显示器和窗口缩放。
- 大规模视图树和集合。
- 自动化交互测试。
- 视觉回归。
- Preview / Test Host。
- API 稳定性、版本与迁移文档。

各阶段可以并行推进，但每次改动都必须以真实需求和可验证结果为依据。

---

# 十九、必须长期避免的架构误区

1. 不要把 GlassUI 永久限制为固定组件库。
2. 不要把 GlassUI 的终极 Framework 愿景误报为当前已经完成。
3. 不要把 SwiftUI 当成 API 名字和语法的复制模板。
4. 不要让业务组件直接依赖 GPU 资源或底层窗口消息。
5. 不要把 Theme 与 Environment 混为一谈。
6. 不要把 Semantic Color 与组件交互状态混为一谈。
7. 不要让所有控件无条件消费 Accent / Tint。
8. 不要把普通内容颜色建立在逐像素黑白反色上。
9. 不要把标准 Material 与 Liquid Glass 归入同一套混乱类型。
10. 不要把 Surface Role、Glass Variant 和 Render Backend 混成一个枚举。
11. 不要把所有 UI 内容设计成 Liquid Glass。
12. 不要假定所有平台都能采样任意桌面或外部窗口背景。
13. 不要把 `glass_clarity` 描述成 SwiftUI 的公开 API。
14. 不要让 State、Binding、Observation 和 Environment 互相代替。
15. 不要让 Runtime、控件和 Renderer 同时拥有冲突的动画状态与调度。
16. 不要把普通动态集合误认为虚拟化集合。
17. 不要让特殊绘制组件自动绕过无障碍和焦点语义。
18. 不要把 Keyboard 等同于 Text Input / IME。
19. 不要要求所有平台逐像素复制彼此的原生界面。
20. 不要为了统一而牺牲平台技术优势。
21. 不要为了理论上的细粒度更新过度复杂化 Runtime。
22. 不要在没有证据时进行大规模重构。
23. 不要在多个平台手工维护相同 Token 而没有权威来源和校验。
24. 不要把未验证、未测试或仅有文档描述的能力标为 Implemented。
25. 不要让 README、Skill、API 文档和实际源码长期冲突。

---

# 二十、最终理想状态

最终，GlassUI 应达到以下开发体验：

开发者能够自然地创建和组合自己的组件、布局与交互，不必反复处理底层绘制、坐标计算、事件分发、GPU 生命周期和窗口消息。

状态变化能够正确驱动界面；身份和生命周期行为可预测；布局、动画、焦点、输入、呈现和无障碍具有统一机制。

开发者主要定义应用品牌、语义和必要的主题配置，框架就能根据当前环境、组件角色和交互状态提供有层次、可读、稳定的视觉表现。

Standard Material 与 Liquid Glass 各司其职。材质能够根据可用背景产生合适表现，在平台不支持或用户辅助功能偏好改变时，仍有清晰可靠的降级方式。

Windows、Android 和 macOS 共享同一套设计契约和组件语义，同时通过各自最合适的原生技术实现。它们不需要拥有相同的 Runtime 或渲染引擎，也不需要逐像素相同。

GlassUI 应能持续演进：增加新能力时优先扩展既有机制，以测试和性能数据验证结果；不因引入新 API 或新视觉特性就推翻已经稳定的系统。

**GlassUI 的最终目标，不是复制 SwiftUI，而是建立一套具有成熟声明式框架理念、清晰设计系统、开放扩展能力和可靠跨平台映射的现代 UI Framework。**

**让开发者能够用少量、自然、清晰的声明式代码，构建复杂、精致、可靠且具有原生体验的应用。**

---

# 二十一、参考资料与规范依据

以下资料用于理解平台 API 和设计思想。它们不意味着 GlassUI 必须逐字复制 Apple 的 API，也不代表 GlassUI 当前已经实现相关能力。引用前应检查其最新可用性、系统版本和平台限制。

## Apple SwiftUI / 2027 系统版参考

- [SwiftUI — What’s New in SwiftUI (WWDC26)](https://developer.apple.com/videos/play/wwdc2026/269/)
- [Apple WWDC26 SwiftUI Guide](https://developer.apple.com/wwdc26/guides/swiftui/)
- [SwiftUI View](https://developer.apple.com/documentation/swiftui/view)
- [SwiftUI EnvironmentValues](https://developer.apple.com/documentation/swiftui/environmentvalues)
- [SwiftUI Layout](https://developer.apple.com/documentation/swiftui/layout)
- [SwiftUI Transaction](https://developer.apple.com/documentation/swiftui/transaction)
- [SwiftUI HierarchicalShapeStyle](https://developer.apple.com/documentation/swiftui/hierarchicalshapestyle)
- [SwiftUI Material](https://developer.apple.com/documentation/swiftui/material)
- [SwiftUI Glass](https://developer.apple.com/documentation/swiftui/glass)
- [SwiftUI GlassEffectContainer](https://developer.apple.com/documentation/swiftui/glasseffectcontainer)
- [Applying Liquid Glass to Custom Views](https://developer.apple.com/documentation/swiftui/applying-liquid-glass-to-custom-views)
- [Apple Human Interface Guidelines — Color](https://developer.apple.com/design/human-interface-guidelines/color)
- [Apple Human Interface Guidelines — Materials](https://developer.apple.com/design/human-interface-guidelines/materials)

## GlassUI 当前项目资料

- [GlassUI Repository](https://github.com/Genlue/GlassUI)
- [GlassUI README](https://github.com/Genlue/GlassUI/blob/main/README.md)
- [SWIFTUI27_MAPPING.md](https://github.com/Genlue/GlassUI/blob/main/SWIFTUI27_MAPPING.md)
- [GLASSUI_DECLARATIVE.md](https://github.com/Genlue/GlassUI/blob/main/docs/GLASSUI_DECLARATIVE.md)
- [GLASSUI_SWIFTUI27.md](https://github.com/Genlue/GlassUI/blob/main/docs/GLASSUI_SWIFTUI27.md)
- [GLASSUI_WINDOWS_API.md](https://github.com/Genlue/GlassUI/blob/main/docs/GLASSUI_WINDOWS_API.md)
- [GlassUI AI Skill](https://github.com/Genlue/GlassUI/blob/main/.agents/skills/glassui/SKILL.md)

## 维护原则

1. 本文件是长期架构方向，不是当前功能清单。
2. 当前实现状态以源码、公开 API 和可执行测试为准。
3. 平台能力必须分别记录，不能跨平台推断。
4. Apple API 的使用以 Apple 官方文档和目标 OS / SDK 的真实可用性为准。
5. 每次修订必须说明修改理由、受影响的架构边界及迁移要求。
6. 当架构愿景与当前实现存在差距时，应记录差距并渐进解决，不得通过模糊表述掩盖。

**本宪章的长期约束：目标清晰、概念准确、职责单一、平台诚实、渐进演进。**
