# GlassUI Windows 交叉螺旋测试记录

> **历史归档（2026-12-31 前）**：本文记录第 1–5 轮交叉螺旋测试的过程与结论，所引用的外部测试工程 `DefaultProject/Test` 已不再随代码演进；现行示例为 `windows/glass-view-demo` 与外部只读测试工程，本文内容不随代码更新，仅作历史参考。
>
> 目标：让全新上下文、空白目录中的独立子代理仅凭 GlassUI 文档与现有 API，从零做出真正可用的 Windows 桌面软件；每轮完整重写、逐轮提高规格，并把真实阻碍回流为组件库通用修复。

## 规则与最终计划（按用户更新）

- 每轮使用**全新子代理**、**空白目录**、**全新上下文**，不得复用上一轮应用源码。
- 至少 5 轮；每轮必须给出可编译工程、运行/无头截图证据、按 P0/P1/P2 归类的问题报告；主代理在轮次之间分派实现子代理修复。
- 软件规格逐轮提高，后续轮次不做最小 demo。
- **第 3 轮**：以 `References/apple-maps-reference.webp`（macOS 地图截图）为视觉参考，必须复刻到足够完美；不达标则用全新空目录继续尝试第 3 轮。其目的是暴露“组件绑定过死/不能自由组合叠层”的通用局限，后续修复不能只针对地图。
- **第 4 轮**：第 3 轮达标后直接采用最高规格应用。
- 第 4 轮后集中完善；**第 5 轮为最终轮**。第 5 轮后无论残留什么问题都停止并完整汇报。

## Round 1 — Lumen Desk（项目/任务管理）

- 目录：`DefaultProject/Test`（启动时为空）；子代理 `glassui-app-builder`（全新上下文）。
- 作品：4 页（工作台/任务/项目/设置）、任务 CRUD、新建 Sheet/Picker、确认删除、Popover、搜索与联合筛选、DisclosureGroup、主题切换、侧栏折叠、滚动与滚动条；约 2347 行 Rust。
- 验证：cargo check/build 通过；11 张真实渲染截图；正常窗口启动冒烟。详细报告：`DefaultProject/Test/GLASS_UI_FEEDBACK.md`。
- 暴露问题与处理：
  - P0 `from_engine` 在 page 录制期间静默毁层 → `GlassEngine::blur_pass` 与 `from_engine/overlay` 加阶段断言，已修复。
  - P0 Sheet 闭包内玻璃控件消失 → 可组合内容闭包改为容器结束自身 D2D 后在无 active D2D、无 clip 下调用（仅 progress ≥ 0.995），raw 绘制用 begin/end；旧字符串入口保持原裁剪/淡入路径。
  - 空白工程需抄 500+ 行宿主 → 合入 `windows/glass-starter`（host.rs + 可运行示例 + --shot + SidebarLiquid + IME 路由 + 清理）。
  - Sheet 操作区写死 / Popover 仅文本 / 图标仅描边 / Text 暴露 DWrite 权重 → `SheetOptions/SheetFrame/draw_options`、`PopoverFrame/draw_with_content`、`IconPath::filled`、`FontWeight` 与泛型 weight；浮层子控件改为采样 role backdrop。
  - 仅 4 个状态、ScrollView set_metrics 清惯性、Toolbar 命中需反推、HistoryNav 强制预留、capture_png 双帧、InputKey 映射等 → 已加入 `OverlayState`、`CheckboxState`、set_metrics 保留速度 + reset_metrics、`ToolbarFrame/draw_frame/measure_items`、`ChromeMetrics.with_history_nav`、`capture_after_present`、`InputKey::from_vk/handle_vk`、10 个业务图标。

## Round 2 — 盈图 Finora / 个人财务与预算中心

- 目录：`DefaultProject/Test/Round2`（空目录启动；子代理 `glassui-round2-builder`，全新上下文）；另有独立备用尝试 `Round2_alt`（`finance-center`，`glassui-round2b-builder`）。
- Finora：5 主视图（总览/流水/预算与目标/账单计划/设置）；50 笔真实账本、5 账户、10 分类、6 预算、3 目标、6 周期账单；f64 金额；共享零基双序列图、Donut/Bar/Sparkline；搜索/IME、类型/分类/时间筛选、4 种排序、分页、空状态；新增/编辑/删除完整模态、校验、预算拦截；四类 State 全接入；深浅色、隐私模式、CSV 导出。
- 验证：cargo check/build exit 0；17 tests 通过（模型 + 真实坐标/字符交互集成）；25 张截图（含 1060×700 窄窗、深色、校验错误、删除确认、展开预算）。报告：`Round2/GLASS_UI_FEEDBACK_ROUND2.md`。
- 备用 finance-center：4 主视图、33 笔交易、4 账户、7 预算、3 目标、图表、新增校验/删除确认；5 tests 通过，8 张截图；报告：`Round2_alt/GLASS_UI_FEEDBACK_ROUND2.md`。
- 本轮反馈与处理：
  - 内容闭包契约在轮次中变化导致 Form/Disclosure raw 内容一度空白 → 已统一文档/Starter/demo 到“无 active D2D、≥0.995”语义；增加 `CONTENT_REVEAL_THRESHOLD` 根导出、`d2d_session`/`raw_then_controls` 助手；后续轮次使用稳定契约。
  - 玻璃侧栏英文副标签裁剪 → `tag_columns` 自适应，窄栏隐藏英文。
  - 无任意定位玻璃面板/自由叠层 → 新增 `GlassPanel`（任意 rect/radius/role/tint/opacity/padding + 可组合内容闭包），见 API 文档 §12.1。
  - Popover 无翻转/避让 → `PopoverPlacement::{Above,Below,Auto}` + `draw_with_content_placed`。
  - 图表无共享域/负值/分页 >5 → `GlassAreaChart::draw_shared`、`GlassBarChart::draw_signed`、`GlassPagination::page_window/draw_windowed`。
  - `with_alpha` 语义误用 → `ColorF::multiply_alpha/with_opacity`（旧 with_alpha 保留绝对覆盖）。
  - SearchField 清除无条件命中 → `SearchFieldFrame` + `draw_frame`/`handle_clear_click`。
  - 滚动条拖拽无路由 → `ScrollViewState::{scrollbar_hit, begin_scrollbar_drag, drag_scrollbar, end_scrollbar_drag}`；Starter 仍缺 WM_MOUSEWHEEL 集成（后续处理）。
  - Slider 数值格式固定 → `SliderState::draw_formatted`。
  - Sparkline 末点裁半 → 内缩 3 dp。
  - 仍待后续轮次：GlassEmptyState 的阶段/内容拆分、多输入绑定宿主、ConfirmationDialog 自适应高度/布局导出、图表坐标轴/图例/命中、主题控制器、retained runtime/无表单布局等。

### 第 2 轮后的自动化快照

- glass-core 15 tests；glass-ui 77 单测 + 1 集成；glass-win 5 + 1 个 GPU ignored；demo/starter `--shot` 退出码 0。
- 文档：`docs/GLASSUI_WINDOWS_API.md`（含 §11 Starter、§12 Round 2 增补）；`windows/glass-starter/README.md`。

## Round 3 — macOS 地图高保真复刻（达标）

- 参考图：`DefaultProject/Test/References/apple-maps-reference.webp`。主尝试：空目录 `Round3`，子代理 `glassui-round3-maps-builder`（全新上下文）；备用 `Round3_alt` 在达标后停止，未作为验收物。
- 交付：`maps-replica` 可运行应用；v4 主图 `screenshots/main.png`（1440×1080 dp @125% → 1800×1350）与状态图 `state_search/state_selected/state_zoom3d/state_noresults.png`；4 版对照迭代与左右参考对比图；`README.md`、`GLASS_UI_FEEDBACK_ROUND3.md`。
- 视觉：纯矢量自绘成都高新高保真地图（约 500 栋 3D 挤出建筑、60 条道路、9 公园、11 湖泊、10 溪流、60+ 中文地名、26 条路名、路牌/POI/蓝点/比例尺），左侧 458×1002 r34 悬浮玻璃侧栏（搜索、G、地点、家/工作/添加圆钮、指南卡、三条玻璃操作行、条款），右侧地图控件/天气卡，整体构图与参考图高度接近。所有玻璃表面使用 `GlassPanel`。
- 交互：`--selftest` 22/22 PASS；真实覆盖搜索/↑↓/Enter/鼠标结果、家/工作/添加切换蓝点+相机+详情卡、+/−/滑杆/滚轮缩放、3D 模式、指南针复位、收藏/共享/标记/报告、POI 点击、天气切换、标签显隐、Esc；cargo check/build 与 5 个 `--shot` 退出码 0；运行模式 5 秒存活。
- 达标判断：视觉构图、玻璃侧栏层次、交互密度已达到高保真复刻要求；剩余差异为雅黑 vs SF 字体、地图细节略简化与均匀磨砂 vs GlassPanel 边缘折射，属于可接受实现差异。
- Round 3 反馈（待 Round 4 后统一修复，通用问题优先）：
  - P0（中段已解决）：开局无任意定位/任意内容玻璃面板 → 已由 `GlassPanel` 解决。
  - P0：无通用命中/事件层，约 40 个热区靠手写 Hits 缓存；`Response` 仅按钮；窗口 HTCAPTION 需重复 hit_test → 拟加 `HitMap<T>` 与后续事件宿主。
  - P0：多个 GlassPanel 各自整页模糊（6 面板=6 次 + Chrome=7 次/帧）→ 已分派 `panel-batch-and-primitives-fixer` 增加一次 prepare + N 次 draw_prepared 共享 role backdrop。
  - P1：GlassPanel 无 blur/saturation/glass 覆盖、tint 不传给子控件；缺面板级光学/抗边缘折射 → 同批修复增加 options.blur_dp/saturation/glass + 内容 ctx 传播 tint/glass。
  - P1：应用自写 250 行 gfx 做圆角裁剪/路径；文本缺 halo/旋转/格式缓存；图标缺地图/定位/公文包/图钉/公交/购物袋/云/指南针 → 同批增加 `rounded_clip`、`Text::halo/rotation_deg`、8 个图标；格式缓存仍未处理。
  - P2：Weight 与 DWRITE 混用、role blur setter、DPI 截图说明、starter 未含 GlassPanel 示例、纯页内玻璃无需 live-liquid 的说明等 → 文档/模板后续完善。

## Round 4 — Glass Studio · 矢量视觉设计工作台（完成）

- 位置：全新空目录 `DefaultProject/Test/Round4`；子代理 `glassui-round4-studio-builder`（全新上下文）。
- 交付：专业三栏矢量设计编辑器，含顶部工具栏、工具轨、图层面板、中央可缩放画布（标尺/网格/8 手柄选中/框选/多选）、右侧 Inspector、底部状态栏。3 套模板（16/18/35 图层）；点选、Shift 多选、框选、拖动移动（8px 吸附/Alt 自由/边界）、8 手柄缩放（Shift 锁比例）、创建矩形/椭圆/文本/便签/箭头/图片占位、复制/删除/隐藏/锁定/z-order、方向键微调、60 步撤销重做、保存点脏标记。
- Inspector：属性/样式/图层 Segmented，无选择时文档概览（统计卡 + Donut 图 + 图例），有选择时 x/y/w/h 步进、文本/便签编辑、Toggle/Slider/色板 Popover、Disclosure 折叠组；设计/预览/资源库三模式；新建/替换确认/导出 Sheet、命令面板（11 条真实命令）、颜色/筛选 Popover(Auto)、Toast、Tooltip；OverlayState 驱动进出。真实 SVG/JSON 导出与 Ctrl+S 保存到磁盘。
- 验证：cargo check/build/test 通过；27 tests（15 模型 + 12 编辑器集成）；18 张 --shot 场景全 exit 0；真实运行窗口鼠标/键盘脚本验证通过（INTRACTION_OK / APP_EXIT=0），2 张运行抓屏。报告：`Round4/GLASS_UI_FEEDBACK_ROUND4.md`。
- 反馈与处理：
  - P0 动态截图取旧帧（Starter 两帧掩盖）→ 第 4 轮后已分派 final-pre-round5-fixer：Starter 改用 render-no-present + `capture_after_present`，更新 README。
  - P0 纯立即模式无 retained 布局/命中/事件树，布局=绘制=命中三份真相；无 GPU 无法测试真实点击 → 结构性局限，短期补 `HitMap<T>`（第 3 轮批次），完整 retained runtime 未做，列入最终审计。
  - P0 模态/浮层焦点与输入所有权缺失 → 仍未解决，需要 ModalHost/retained 运行时；列入最终报告。
  - P0 内容揭示阈值 0.995 期间无内容热区 → 已分派 final-pre-round5-fixer 给 SheetFrame/PopoverFrame 加 content_ready；彻底解决仍需事件宿主。
  - P1：Sheet 内容无裁剪/溢出校验、Popover 缺 tint/scrim 选项、GlassScrollView 不可混排玻璃控件、Tooltip 无 Auto、GlassPanel 重复模糊、无无 GPU UI 测试、TextField 无 Options/焦点绑定、Icon 缺设计/文件图标 → 其中 GlassPanel 批量（prepare+draw_prepared + 光学覆盖）已由 panel-batch 批次解决；Tooltip Auto/测量、设计图标、颜色工具、Button 禁用弱化已由 final-pre-round5-fixer 实现；其余列入最终报告。
  - P2：Starter 缺滚轮/中键/修饰键、Button disabled 不绘制、Toast 固定布局/计时、hex 字符串 API、控件统一键盘焦点/UIA、文档/Starter 漂移 → hex/Button 已在本批修复；滚轮/Toast/UIA/焦点运行时仍未解决。

### Round 4 前已合入的通用增强（Round 3 反馈）

- `GlassPanelOptions` 新增 blur_dp/saturation/glass；`GlassPanel::prepare` 一次模糊 + `draw_prepared` 多面板共享 role backdrop，tint/glass 传播给内容闭包；`rounded_clip/rounded_clip_radius` 通用圆角裁剪；`Text::halo/rotation_deg`；`HitMap<T>` 顶层优先命中表；8 个新图标（Map/Location/Briefcase/Pin/Bus/Bag/Cloud/Compass）。自动化：glass-core 15、glass-ui 89+1、glass-win 5+1 ignored（G 末次报告；之后 H 批次仍在进行）。

## Round 5 — 最终轮（待启动）

- 计划：第 4 轮后最终修复批次完成即启动，使用全新空目录 `DefaultProject/Test/Round5` 与全新子代理；主题为最高规格桌面音乐库/播放工作台。
- 第 5 轮后不再开新轮；主代理停止继续改动并完整汇报剩余问题与最终审计。
