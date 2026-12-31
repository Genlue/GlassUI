//! 纯逻辑模型：页面枚举、CLI 解析、活动列表、组件索引与图表演示数据。
//!
//! 这里没有任何窗口 / GPU / 运行时依赖，全部是普通函数，可直接在 `cargo test` 里断言。
//! 写声明式应用的好习惯：把业务规则抽成纯函数，`App::body` 只负责把状态映射成 Element。

use glass_view::prelude::*;

/// 版本号（设置页 About 用；侧栏 footer 默认不声明）。
pub const APP_VERSION: &str = "0.1.0";
/// 「组件演示」统计卡的目标次数（组件库页每点一次「记录一次演示」+1）。
pub const DEMO_GOAL: u32 = 12;

// =====================================================================================
// 页面与 CLI
// =====================================================================================

/// 四个 detail 页面；侧栏导航、`Ctrl+1..4` 与 `--page` 都切换它。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// 概览（`--page overview` / `0`，默认）。
    Overview,
    /// 组件库（`--page components` / `1`）。
    Components,
    /// 材质与光学（`--page materials` / `2`）。
    Materials,
    /// 设置（`--page settings` / `3`）。
    Settings,
}

impl Page {
    pub const ALL: [Page; 4] = [Page::Overview, Page::Components, Page::Materials, Page::Settings];

    /// 解析 `--page` 的值：英文名 / 0..3 / 中文名；未知值返回 `None`（调用方回退到概览）。
    pub fn parse(text: &str) -> Option<Page> {
        match text.trim().to_ascii_lowercase().as_str() {
            "overview" | "0" | "概览" => Some(Page::Overview),
            "components" | "1" | "组件库" | "组件" => Some(Page::Components),
            "materials" | "2" | "材质与光学" | "材质" => Some(Page::Materials),
            "settings" | "3" | "设置" => Some(Page::Settings),
            _ => None,
        }
    }

    /// 侧栏 `SidebarSpec::active(index)` 用的下标（0..=3）。
    pub fn index(self) -> usize {
        match self {
            Page::Overview => 0,
            Page::Components => 1,
            Page::Materials => 2,
            Page::Settings => 3,
        }
    }

    /// 下标 → 页面（`Ctrl+1..4` 用）。
    pub fn from_index(index: usize) -> Page {
        Self::ALL[index.min(Self::ALL.len() - 1)]
    }

    /// 52dp 标题栏里的短标题。
    pub fn title(self) -> &'static str {
        match self {
            Page::Overview => "概览",
            Page::Components => "组件库",
            Page::Materials => "材质与光学",
            Page::Settings => "设置",
        }
    }

    /// 页头大标题下方的副标题（设置页「显示副标题」关闭时隐藏）。
    pub fn subtitle(self) -> &'static str {
        match self {
            Page::Overview => "GlassUI 声明式展示应用 · 所有界面都是 State → Element 的纯函数，运行时负责布局、命中、动画与渲染。",
            Page::Components => "按钮、选择、输入、图表、形状与浮层的完整控件集 · 顶部搜索框实时过滤组件条目与下方分组。",
            Page::Materials => "同一块彩色背景上的 8 种 GlassSurfaceRole 对比 · 拖动浓度滑块、切换深色外观、观察深色岛与光学要点。",
            Page::Settings => "应用标题、外观、圆角、密度与恢复默认 · 每一项都直接写入 State 并立即生效。",
        }
    }
}

/// `--overlay <name>` 预设：启动时直接把某个浮层打开（截图脚本方便）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayPreset {
    Sheet,
    Alert,
    ActionSheet,
    Popover,
    Menu,
}

impl OverlayPreset {
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "sheet" => Some(OverlayPreset::Sheet),
            "alert" => Some(OverlayPreset::Alert),
            "actionsheet" | "action-sheet" | "action_sheet" => Some(OverlayPreset::ActionSheet),
            "popover" => Some(OverlayPreset::Popover),
            "menu" => Some(OverlayPreset::Menu),
            _ => None,
        }
    }
}

/// 应用级启动参数（宿主把除自己消费的 `--shot / --dark / --click …` 之外的参数原样留在 `AppCx::args()`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Startup {
    pub page: Page,
    pub overlay: Option<OverlayPreset>,
    pub filter: String,
    pub expand: bool,
}

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    let i = args.iter().position(|a| a == flag)?;
    args.get(i + 1).cloned()
}

/// 解析 `--page`：`overview|components|materials|settings` 或 `0..3`；未知值静默回退概览。
pub fn parse_page_arg(args: &[String]) -> Page {
    arg_value(args, "--page").as_deref().and_then(Page::parse).unwrap_or(Page::Overview)
}

/// 解析全部应用级启动参数。
pub fn parse_startup(args: &[String]) -> Startup {
    Startup {
        page: parse_page_arg(args),
        overlay: arg_value(args, "--overlay").as_deref().and_then(OverlayPreset::parse),
        filter: arg_value(args, "--filter").unwrap_or_default(),
        expand: args.iter().any(|a| a == "--expand"),
    }
}

/// Sheet 邀请表单的纯函数校验：`Ok(())` 才能点「发送邀请」。
pub fn validate_invite(name: &str, email: &str) -> Result<(), &'static str> {
    if name.trim().is_empty() {
        return Err("名称不能为空");
    }
    let email = email.trim();
    if email.is_empty() {
        return Err("邮箱不能为空");
    }
    if !email.contains('@') || email.starts_with('@') || email.ends_with('@') {
        return Err("邮箱格式不正确：需要包含 @ 且两侧非空");
    }
    Ok(())
}

// =====================================================================================
// 最近活动（概览页可删除的 keyed 列表）
// =====================================================================================

/// 一条活动。`tone` 是配色槽位（见 `pages::tone_color`），`Icon` 直接来自 `glass_view` 的重导出。
#[derive(Clone, Debug, PartialEq)]
pub struct Activity {
    pub id: u32,
    pub icon: Icon,
    pub title: String,
    pub detail: String,
    pub time: String,
    pub tone: u8,
}

/// 示例活动（5 条，足够让概览的活动列表出现滚动条）。
pub fn seed_activities() -> Vec<Activity> {
    vec![
        Activity { id: 1, icon: Icon::Sparkle, title: "声明式视图层接入 window_shell".into(), detail: "贴边浓玻璃侧栏 + 交通灯 + 侧栏切换胶囊".into(), time: "刚刚".into(), tone: 0 },
        Activity { id: 2, icon: Icon::Grid, title: "组件库补齐 Picker 与 Stepper".into(), detail: "菜单风格下拉、数字步进器、单选组与复选框".into(), time: "5 分钟前".into(), tone: 3 },
        Activity {
            id: 3,
            icon: Icon::Palette,
            title: "材质与光学页完成 8 种角色对比".into(),
            detail: "Sidebar / Popover / Toolbar / Chrome / Toast / Modal / Inspector / ContextMenu".into(),
            time: "18 分钟前".into(),
            tone: 1,
        },
        Activity { id: 4, icon: Icon::PieChart, title: "图表族接入演示数据".into(), detail: "柱状 / 面积 / 环形 / 迷你趋势线由 State 实时驱动".into(), time: "1 小时前".into(), tone: 2 },
        Activity { id: 5, icon: Icon::Gear, title: "设置页支持恢复默认".into(), detail: "一次性重置全部演示 State（保留当前页面）".into(), time: "今天 09:20".into(), tone: 4 },
    ]
}

/// 下一个活动 id（当前最大 id + 1）。
pub fn next_activity_id(list: &[Activity]) -> u32 {
    list.iter().map(|a| a.id).max().unwrap_or(0) + 1
}

/// 插入到最前面（最近活动在顶部）；自动分配唯一 id。
pub fn push_activity(list: &mut Vec<Activity>, mut activity: Activity) -> u32 {
    activity.id = next_activity_id(list);
    let id = activity.id;
    list.insert(0, activity);
    id
}

/// 删除一条活动；返回是否真的删除了。
pub fn remove_activity(list: &mut Vec<Activity>, id: u32) -> bool {
    let before = list.len();
    list.retain(|a| a.id != id);
    list.len() != before
}

/// 概览统计卡的迷你趋势：前 6 天固定，最后一点 = 当前活动条数（删行后跟着降）。
pub fn activity_trend(count: usize) -> Vec<f32> {
    vec![2.0, 3.0, 3.0, 4.0, 4.0, 5.0, count as f32]
}

// =====================================================================================
// 组件索引（组件库页：search_field 实时过滤 + keyed 列表）
// =====================================================================================

/// 组件索引的 6 个分组 id（同时用于分组显示的条件与过滤）。
pub const G_BUTTONS: &str = "buttons";
pub const G_SELECTION: &str = "selection";
pub const G_INPUT: &str = "input";
pub const G_CHARTS: &str = "charts";
pub const G_SHAPES: &str = "shapes";
pub const G_OVERLAYS: &str = "overlays";

/// 一行组件条目：名称、分组、提示与图标（全部静态字符串）。
#[derive(Clone, Copy, Debug)]
pub struct ComponentEntry {
    pub group_id: &'static str,
    pub group: &'static str,
    pub name: &'static str,
    pub hint: &'static str,
    pub icon: Icon,
}

/// 组件索引表（顺序即展示顺序；`name` 在表内唯一，可直接当 keyed 列表的 key）。
pub fn component_entries() -> &'static [ComponentEntry] {
    &[
        ComponentEntry { group_id: G_BUTTONS, group: "按钮", name: "Button 按钮", hint: "Glass / Prominent / Bordered / 图标 / 禁用", icon: Icon::Star },
        ComponentEntry { group_id: G_BUTTONS, group: "按钮", name: "IconButton 图标按钮", hint: "prominent / radius / icon_size", icon: Icon::Heart },
        ComponentEntry { group_id: G_BUTTONS, group: "按钮", name: "Counter 计数器", hint: "State<i32> 读写与重置", icon: Icon::Plus },
        ComponentEntry { group_id: G_SELECTION, group: "选择", name: "Toggle 开关", hint: "双向绑定 State<bool>", icon: Icon::Check },
        ComponentEntry { group_id: G_SELECTION, group: "选择", name: "Slider 滑块", hint: "label / slider_range 0–100", icon: Icon::Sliders },
        ComponentEntry { group_id: G_SELECTION, group: "选择", name: "Segmented 分段", hint: "每日 / 每周 / 每月切换图表数据", icon: Icon::Columns },
        ComponentEntry { group_id: G_SELECTION, group: "选择", name: "Picker 下拉", hint: "菜单风格弹层 · 切换配色", icon: Icon::ChevronDown },
        ComponentEntry { group_id: G_SELECTION, group: "选择", name: "Checkbox 复选框", hint: "整行可点 / 禁用示例", icon: Icon::Check },
        ComponentEntry { group_id: G_SELECTION, group: "选择", name: "RadioGroup 单选", hint: "horizontal(true) 单行槽位", icon: Icon::Circle },
        ComponentEntry { group_id: G_SELECTION, group: "选择", name: "Stepper 步进器", hint: "0..=20 步长 1 · 边界置灰", icon: Icon::Plus },
        ComponentEntry { group_id: G_SELECTION, group: "选择", name: "Disclosure 折叠", hint: "展开 / 收起带过渡", icon: Icon::ChevronRight },
        ComponentEntry { group_id: G_INPUT, group: "输入", name: "TextField 输入框", hint: "实时预览输入内容", icon: Icon::Text },
        ComponentEntry { group_id: G_INPUT, group: "输入", name: "SecureField 密码框", hint: "掩码 ••••••", icon: Icon::Lock },
        ComponentEntry { group_id: G_INPUT, group: "输入", name: "SearchField 搜索框", hint: "独立 State · 实时内容", icon: Icon::Search },
        ComponentEntry { group_id: G_INPUT, group: "输入", name: "TextEditor 多行编辑", hint: "min / max height · Enter 换行", icon: Icon::Pencil },
        ComponentEntry { group_id: G_CHARTS, group: "进度与图表", name: "Progress 线性进度", hint: "带 label 与 .animation 弹簧", icon: Icon::TrendUp },
        ComponentEntry { group_id: G_CHARTS, group: "进度与图表", name: "ProgressRing 环形进度", hint: "progress_ring(level, 54)", icon: Icon::Refresh },
        ComponentEntry { group_id: G_CHARTS, group: "进度与图表", name: "Gauge 仪表弧", hint: "270° 弧 + 中心百分比", icon: Icon::Compass },
        ComponentEntry { group_id: G_CHARTS, group: "进度与图表", name: "BarChart 柱状图", hint: "有符号柱 + 共享 0 基线", icon: Icon::Grid },
        ComponentEntry { group_id: G_CHARTS, group: "进度与图表", name: "AreaChart 面积图", hint: "随配色与强度变化", icon: Icon::TrendUp },
        ComponentEntry { group_id: G_CHARTS, group: "进度与图表", name: "DonutChart 环形图", hint: "首段随强度变化", icon: Icon::PieChart },
        ComponentEntry { group_id: G_CHARTS, group: "进度与图表", name: "Sparkline 迷你趋势", hint: "1.8dp 折线 + 末端圆点", icon: Icon::TrendUp },
        ComponentEntry { group_id: G_SHAPES, group: "其它", name: "Badge 徽标", hint: "badge() / .badge(..) / .badge_dot()", icon: Icon::Bell },
        ComponentEntry { group_id: G_SHAPES, group: "其它", name: "Divider 分隔线", hint: "thickness / fg", icon: Icon::Minus },
        ComponentEntry { group_id: G_SHAPES, group: "其它", name: "Rectangle 色块", hint: "色板 / 圆点 / 描边 / 自绘进度条", icon: Icon::Rectangle },
        ComponentEntry { group_id: G_SHAPES, group: "其它", name: "ScrollView 长列表", hint: "裁剪 + 可拖 thumb（14 条）", icon: Icon::Layers },
        ComponentEntry { group_id: G_OVERLAYS, group: "浮层与反馈", name: "Sheet 模态表单", hint: "输入 + 校验 + 确认", icon: Icon::Pencil },
        ComponentEntry { group_id: G_OVERLAYS, group: "浮层与反馈", name: "Alert 确认对话框", hint: "Destructive + Cancel", icon: Icon::Warning },
        ComponentEntry { group_id: G_OVERLAYS, group: "浮层与反馈", name: "ActionSheet 操作表", hint: "纵向按钮 + Cancel 置底", icon: Icon::Share },
        ComponentEntry { group_id: G_OVERLAYS, group: "浮层与反馈", name: "Popover 锚定气泡", hint: "自动翻转 · 点击外部关闭", icon: Icon::Info },
        ComponentEntry { group_id: G_OVERLAYS, group: "浮层与反馈", name: "Menu 菜单", hint: "icon / shortcut / disabled / separator", icon: Icon::More },
        ComponentEntry { group_id: G_OVERLAYS, group: "浮层与反馈", name: "Tooltip 悬停提示", hint: "约 500ms 延迟", icon: Icon::Info },
        ComponentEntry { group_id: G_OVERLAYS, group: "浮层与反馈", name: "Toast 通知", hint: "Info / Success / Warning + action", icon: Icon::Bell },
    ]
}

/// 单条是否匹配查询词（不区分大小写；空查询匹配全部）。
pub fn entry_matches(entry: &ComponentEntry, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let haystack = format!("{} {} {} {}", entry.name, entry.group, entry.group_id, entry.hint).to_lowercase();
    haystack.contains(&q)
}

/// 过滤后的条目（保持原顺序）；`for_each` 直接用它渲染 keyed 列表。
pub fn filter_entries(query: &str) -> Vec<&'static ComponentEntry> {
    component_entries().iter().filter(|e| entry_matches(e, query)).collect()
}

/// 某个分组在当前查询下是否应该显示（空查询显示全部分组）。
pub fn group_visible(query: &str, group_id: &str) -> bool {
    if query.trim().is_empty() {
        return true;
    }
    component_entries().iter().any(|e| e.group_id == group_id && entry_matches(e, query))
}

/// 分组对应的强调色（索引行圆点 / 徽标）。
pub fn group_color(group_id: &str) -> ColorF {
    match group_id {
        G_BUTTONS => ColorF::from_hex(0x4C8DFF),
        G_SELECTION => ColorF::from_hex(0x8B5CF6),
        G_INPUT => ColorF::from_hex(0x14B8A6),
        G_CHARTS => ColorF::from_hex(0x22C55E),
        G_SHAPES => ColorF::from_hex(0xF59E0B),
        _ => ColorF::from_hex(0xEC4899),
    }
}

// =====================================================================================
// 图表 / 进度演示数据（组件库页 & 概览页共用）
// =====================================================================================

/// 范围分段标签（`segmented` 的三个选项）。
pub const RANGE_LABELS: [&str; 3] = ["每日", "每周", "每月"];
/// 配色名称（`picker` 的三个选项）。
pub const PALETTE_LABELS: [&str; 3] = ["极光蓝", "森林绿", "日落橙"];

const BARS: [[f32; 7]; 3] = [
    [4.0, 7.0, 3.0, 9.0, 6.0, 11.0, 5.0],
    [12.0, 9.0, 14.0, 8.0, 16.0, 11.0, 13.0],
    [7.0, 5.0, 8.0, -3.0, 6.0, 9.0, 4.0], // 含负值：展示有符号柱
];
const AREAS: [[f32; 8]; 3] = [[2.0, 5.0, 4.0, 8.0, 6.0, 9.0, 7.0, 11.0], [3.0, 4.0, 6.0, 5.0, 7.0, 8.0, 10.0, 9.0], [1.0, 3.0, 2.0, 5.0, 4.0, 6.0, 8.0, 7.0]];
const SPARK: [f32; 8] = [3.0, 5.0, 4.0, 7.0, 6.0, 9.0, 8.0, 12.0];

/// 把任意图表数据按「演示强度」缩放：`level` 夹到 0..=1，非有限值归零。
pub fn scaled(values: &[f32], level: f32) -> Vec<f32> {
    let l = if level.is_finite() { level.clamp(0.0, 1.0) } else { 0.0 };
    let factor = 0.45 + 0.85 * l; // level=0 → 0.45×，level=1 → 1.30×
    values.iter().map(|v| if v.is_finite() { v * factor } else { 0.0 }).collect()
}

/// 柱状图数据：按范围（0 每日 / 1 每周 / 2 每月）选基准，再乘强度系数。
pub fn bar_data(mode: usize, level: f32) -> Vec<f32> {
    scaled(&BARS[mode.min(BARS.len() - 1)], level)
}

/// 面积图数据：同上。
pub fn area_data(mode: usize, level: f32) -> Vec<f32> {
    scaled(&AREAS[mode.min(AREAS.len() - 1)], level)
}

/// 环形图数据：第一段随强度增长（18 → 46），占比实时变化。
pub fn donut_data(level: f32) -> Vec<f32> {
    let l = if level.is_finite() { level.clamp(0.0, 1.0) } else { 0.0 };
    vec![18.0 + 28.0 * l, 24.0, 16.0, 12.0, 8.0, 6.0]
}

/// 迷你趋势线数据。
pub fn spark_data(level: f32) -> Vec<f32> {
    scaled(&SPARK, level)
}

/// 配色表：`(名称, 颜色)`；下标越界时回绕。
pub fn palette(index: usize) -> (&'static str, ColorF) {
    match index % 3 {
        0 => ("极光蓝", ColorF::from_hex(0x4C8DFF)),
        1 => ("森林绿", ColorF::from_hex(0x22C55E)),
        _ => ("日落橙", ColorF::from_hex(0xF59E0B)),
    }
}

/// 「已完成 / 目标」比例（钳到 0..=1；目标为 0 或非有限时返回 0）。
pub fn done_ratio(done: u32, goal: u32) -> f32 {
    if goal == 0 {
        return 0.0;
    }
    (done as f32 / goal as f32).clamp(0.0, 1.0)
}

/// 百分比文案：`0.62` → `"62%"`。
pub fn percent(value: f32) -> String {
    let v = if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 };
    format!("{:.0}%", v * 100.0)
}

/// 组件库「ScrollView 长列表」的 14 行示例数据。
#[derive(Clone, Copy, Debug)]
pub struct DemoRow {
    pub id: u32,
    pub title: &'static str,
    pub icon: Icon,
    pub tone: u8,
}

pub fn demo_rows() -> Vec<DemoRow> {
    const TITLES: [&str; 14] = [
        "声明式 Element 树",
        "State 订阅与脏标记",
        "keyed for_each 协调",
        "自动布局引擎",
        "命中与事件分发",
        "焦点环与键盘路由",
        "文本输入与 IME",
        "弹簧动画",
        "窗口外壳 window_shell",
        "浮层与 Toast",
        "图表族",
        "Picker 弹层",
        "滚动与裁剪",
        "暗色材质解析",
    ];
    const ICONS: [Icon; 14] =
        [Icon::Layers, Icon::Refresh, Icon::Grid, Icon::Columns, Icon::Cursor, Icon::Sliders, Icon::Text, Icon::Sparkle, Icon::SidebarLeft, Icon::Info, Icon::PieChart, Icon::ChevronDown, Icon::Sort, Icon::Moon];
    TITLES.iter().enumerate().map(|(i, title)| DemoRow { id: i as u32 + 1, title, icon: ICONS[i % ICONS.len()], tone: (i % 5) as u8 }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn page_parse_and_cli_accept_names_indices_and_host_flags() {
        assert_eq!(Page::parse("overview"), Some(Page::Overview));
        assert_eq!(Page::parse(" Components "), Some(Page::Components));
        assert_eq!(Page::parse("MATERIALS"), Some(Page::Materials));
        assert_eq!(Page::parse("3"), Some(Page::Settings));
        assert_eq!(Page::parse("设置"), Some(Page::Settings));
        assert_eq!(Page::parse("nope"), None);
        for (i, page) in Page::ALL.iter().enumerate() {
            assert_eq!(page.index(), i);
            assert_eq!(Page::from_index(i), *page);
        }
        assert_eq!(Page::from_index(99), Page::Settings); // 越界夹到最后一页

        let start = parse_startup(&args(&["glass-demo.exe"]));
        assert_eq!(start, Startup { page: Page::Overview, overlay: None, filter: String::new(), expand: false });

        // 宿主自己的 --shot / --dark / --click 混在一起也能解析
        let start = parse_startup(&args(&["app", "--page", "components", "--dark", "--click", "10,20", "--overlay", "Sheet", "--filter", "picker", "--expand"]));
        assert_eq!(start.page, Page::Components);
        assert_eq!(start.overlay, Some(OverlayPreset::Sheet));
        assert_eq!(start.filter, "picker");
        assert!(start.expand);

        assert_eq!(parse_page_arg(&args(&["app", "--page", "2"])), Page::Materials);
        assert_eq!(parse_page_arg(&args(&["app", "--page", "materials"])), Page::Materials);
        assert_eq!(parse_page_arg(&args(&["app", "--page", "nope"])), Page::Overview);
        assert_eq!(parse_page_arg(&args(&["app"])), Page::Overview);
        assert_eq!(OverlayPreset::parse("action-sheet"), Some(OverlayPreset::ActionSheet));
        assert_eq!(OverlayPreset::parse("popover"), Some(OverlayPreset::Popover));
        assert_eq!(OverlayPreset::parse("bogus"), None);
    }

    #[test]
    fn invite_validation_and_activity_helpers() {
        assert!(validate_invite("林小满", "lin@example.com").is_ok());
        assert_eq!(validate_invite("   ", "a@b.c"), Err("名称不能为空"));
        assert_eq!(validate_invite("林", "  "), Err("邮箱不能为空"));
        assert!(validate_invite("林", "lin.example.com").is_err());
        assert!(validate_invite("林", "@example.com").is_err());
        assert!(validate_invite("林", "lin@").is_err());

        let mut list = seed_activities();
        assert_eq!(list.len(), 5);
        assert_eq!(next_activity_id(&list), 6);
        assert_eq!(next_activity_id(&[]), 1);

        let id = push_activity(&mut list, Activity { id: 0, icon: Icon::Mail, title: "已邀请 林小满".into(), detail: "邀请邮件已发送".into(), time: "刚刚".into(), tone: 0 });
        assert_eq!(id, 6);
        assert_eq!(list.first().unwrap().title, "已邀请 林小满"); // 新的在最前
        assert_eq!(list.len(), 6);

        assert!(remove_activity(&mut list, 6));
        assert!(!remove_activity(&mut list, 6)); // 已删除
        assert_eq!(list.len(), 5);
        assert_eq!(activity_trend(5).last(), Some(&5.0));
        assert_eq!(activity_trend(3).last(), Some(&3.0));
        assert_eq!(activity_trend(0).len(), 7);
    }

    #[test]
    fn component_filter_is_case_insensitive_and_group_aware() {
        let all = component_entries();
        assert!(all.len() >= 30, "索引应覆盖全部控件");
        assert_eq!(filter_entries("").len(), all.len());
        assert_eq!(filter_entries("   ").len(), all.len());

        // 大小写不敏感；名称在表内唯一（可作 keyed 列表的 key）
        let picker = filter_entries("PICKER");
        assert!(picker.iter().any(|e| e.name == "Picker 下拉"));
        assert!(picker.iter().all(|e| entry_matches(e, "picker")));
        let names: std::collections::HashSet<&str> = all.iter().map(|e| e.name).collect();
        assert_eq!(names.len(), all.len());

        // 中文分组名 / 提示词都能命中；分组可见性与条目过滤一致
        assert!(filter_entries("图表").len() >= 7);
        assert!(group_visible("图表", G_CHARTS));
        assert!(!group_visible("图表", G_BUTTONS));
        assert!(group_visible("", G_BUTTONS)); // 空查询显示全部分组
        assert!(filter_entries("zzz-no-such-widget").is_empty());
        assert!(!group_visible("zzz-no-such-widget", G_OVERLAYS));
    }

    #[test]
    fn chart_data_scales_with_level_and_never_panics() {
        let low = bar_data(0, 0.0);
        let high = bar_data(0, 1.0);
        assert_eq!(low.len(), 7);
        assert!(high[0] > low[0]);
        assert!((high[0] - 4.0 * 1.30).abs() < 1e-5);

        // 越界 / 非有限输入都夹取，不产生 NaN
        assert_eq!(bar_data(9, 5.0), bar_data(2, 1.0));
        assert!(bar_data(0, f32::NAN).iter().all(|v| v.is_finite()));
        assert!(area_data(1, -3.0).iter().all(|v| v.is_finite()));
        assert!(scaled(&[f32::INFINITY, 2.0], 0.5).iter().all(|v| v.is_finite()));

        // 环形图首段随强度增长；趋势线长度固定
        let d0 = donut_data(0.0);
        let d1 = donut_data(1.0);
        assert_eq!(d0.len(), 6);
        assert!(d1[0] > d0[0]);
        assert_eq!(spark_data(0.5).len(), SPARK.len());
    }

    #[test]
    fn ratios_palette_and_demo_rows() {
        assert_eq!(done_ratio(0, DEMO_GOAL), 0.0);
        assert_eq!(done_ratio(DEMO_GOAL, DEMO_GOAL), 1.0);
        assert_eq!(done_ratio(99, DEMO_GOAL), 1.0); // 钳到 1
        assert_eq!(done_ratio(3, 0), 0.0);
        assert_eq!(percent(0.62), "62%");
        assert_eq!(percent(1.7), "100%");
        assert_eq!(percent(f32::NAN), "0%");

        assert_eq!(palette(0).0, "极光蓝");
        assert_eq!(palette(1).0, "森林绿");
        assert_eq!(palette(2).0, "日落橙");
        assert_eq!(palette(5).0, "日落橙"); // 回绕

        let rows = demo_rows();
        assert_eq!(rows.len(), 14);
        let ids: std::collections::HashSet<u32> = rows.iter().map(|r| r.id).collect();
        assert_eq!(ids.len(), 14);
        assert!(rows.iter().all(|r| !r.title.is_empty() && r.tone < 5));
    }
}
