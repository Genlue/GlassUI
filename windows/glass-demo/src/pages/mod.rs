//! 页面层：四页 Element 树 + 共享样式助手 + 侧栏描述 + 根节点浮层。
//!
//! 约定：每个 `*_page(app, cx) -> Element` 都是「读状态 → 返回 Element」的纯函数；
//! 写操作只发生在回调 / 双向绑定里。没有手算坐标：尺寸全靠 `.width/.height/.flex` 与自动布局。

mod components;
mod materials;
mod overview;
mod settings;

use glass_view::prelude::*;

use crate::app::{DemoApp, Flash};
use crate::data::{self, Activity, Page};

// =====================================================================================
// 调色板与主题助手
// =====================================================================================

pub const ACCENT: ColorF = ColorF::from_hex(0x4C8DFF);
pub const GREEN: ColorF = ColorF::from_hex(0x22C55E);
pub const AMBER: ColorF = ColorF::from_hex(0xF59E0B);
pub const PURPLE: ColorF = ColorF::from_hex(0x8B5CF6);
pub const PINK: ColorF = ColorF::from_hex(0xEC4899);
pub const TEAL: ColorF = ColorF::from_hex(0x14B8A6);

const MUTED_LIGHT: ColorF = ColorF::rgba(0.38, 0.41, 0.48, 0.96);
const MUTED_DARK: ColorF = ColorF::rgba(0.70, 0.73, 0.80, 0.88);

/// 次要文字色（跟随明暗）。
pub fn muted(dark: bool) -> ColorF {
    if dark {
        MUTED_DARK
    } else {
        MUTED_LIGHT
    }
}

/// 行 / 胶囊的浅色底（跟随明暗）。
pub fn surface(dark: bool) -> ColorF {
    if dark {
        ColorF::rgba(1.0, 1.0, 1.0, 0.07)
    } else {
        ColorF::rgba(1.0, 1.0, 1.0, 0.62)
    }
}

/// 凹陷轨道 / 空进度槽的颜色（跟随明暗）。
pub fn inset(dark: bool) -> ColorF {
    if dark {
        ColorF::rgba(1.0, 1.0, 1.0, 0.12)
    } else {
        ColorF::rgba(0.0, 0.0, 0.0, 0.08)
    }
}

/// 活动色调槽位 → 颜色。
pub fn tone_color(tone: u8) -> ColorF {
    match tone {
        0 => ACCENT,
        1 => GREEN,
        2 => AMBER,
        3 => PURPLE,
        _ => PINK,
    }
}

// =====================================================================================
// 共享布局助手
// =====================================================================================

/// 每页顶部的 SwiftUI 27 顶栏（`TypeScale::top_bar_height_dp()`，默认 50.4dp）：**大号粗体标题水平居中**，左右为对称槽位。
/// `right` 里的元素靠右排布；标题居中在 detail 区域（不随右侧控件宽度漂移）。
pub fn titlebar(_cx: &Cx, title: &str, right: Vec<Element>) -> Element {
    top_bar(title, vec![], right)
}

/// 可滚动 detail：顶栏（带滚动边缘渐进磨砂，浮在滚动内容之上）+ 占满剩余高度的 `scroll_view`
/// （内容超出一屏时出现右侧可拖 thumb）。
pub fn page_scroll(titlebar: Element, key: &str, content: Element) -> Element {
    let bar_h = TypeScale::top_bar_height_dp();
    // 滚动内容顶部空出顶栏高度：初始时内容从顶栏下方开始；滚动后内容滑到顶栏下面，
    // 由 `.scroll_edge_blur()` 合成的顶部渐进磨砂带罩住。
    let body = scroll_view(
        vstack(vec![spacer().height(bar_h), content.key(format!("{key}-content"))]).spacing(0.0),
    )
    .key(format!("{key}-scroll"))
    .flex(1.0);
    zstack(vec![
        body,
        vstack(vec![titlebar.scroll_edge_blur(), spacer()]).spacing(0.0).fill(),
    ])
    .flex(1.0)
}

/// 页面大标题（`TypeScale::large_title_dp()` Bold，SwiftUI 27 large title）+ 副标题（`subheadline_dp()` Medium）+ 右侧徽标 / 按钮。
pub fn page_header(dark: bool, show_subtitle: bool, title: &str, subtitle: &str, right: Vec<Element>) -> Element {
    let mut left = vec![text(title.to_string()).font_size(TypeScale::large_title_dp()).font_weight(FontWeight::Bold)];
    if show_subtitle {
        left.push(text(subtitle.to_string()).font_size(TypeScale::subheadline_dp()).font_weight(FontWeight::Medium).fg(muted(dark)).wrap(true));
    }
    let mut kids = vec![vstack(left).spacing(2.0).flex(1.0)];
    kids.extend(right);
    hstack(kids).spacing(12.0).align(Align::Center)
}

/// 组件库 / 材质页的分节**纯色**卡片：编号 + `headline_dp()` Bold 标题 + 说明 + 分隔线 + 子控件。
pub fn section_panel(dark: bool, code: &str, title: &str, desc: &str, radius: f32, children: Vec<Element>) -> Element {
    let mut col = vec![
        hstack(vec![
            text(code.to_string()).font_size(TypeScale::caption_dp()).font_weight(FontWeight::Black).fg(ACCENT),
            text(title.to_string()).font_size(TypeScale::headline_dp()).font_weight(FontWeight::Bold),
            spacer(),
        ])
            .spacing(8.0)
            .align(Align::Center),
        text(desc.to_string()).font_size(TypeScale::caption_dp() + 1.0).font_weight(FontWeight::Medium).fg(muted(dark)).wrap(true),
        divider(),
    ];
    col.extend(children);
    card(vstack(col).spacing(10.0)).key(format!("section-{code}")).radius(radius).padding(15.0)
}

/// 左侧「标题 + 说明」两行、右侧任意控件的设置行。
pub fn labeled_row(dark: bool, title: &str, hint: &str, control: Element) -> Element {
    hstack(vec![
        vstack(vec![
            text(title.to_string()).font_size(TypeScale::subheadline_dp()).font_weight(FontWeight::SemiBold),
            text(hint.to_string()).font_size(TypeScale::caption_dp()).font_weight(FontWeight::Medium).fg(muted(dark)).wrap(true),
        ])
        .spacing(2.0)
        .flex(1.0),
        control,
    ])
    .spacing(12.0)
    .align(Align::Center)
}

// =====================================================================================
// 页面分发 + 侧栏 + 根节点浮层
// =====================================================================================

/// `App::body` 的 detail：当前页面的完整 Element 树（每页自带 52dp 标题栏）。
pub fn page(app: &DemoApp, cx: &mut Cx) -> Element {
    match app.page.get() {
        Page::Overview => overview::overview_page(app, cx),
        Page::Components => components::components_page(app, cx),
        Page::Materials => materials::materials_page(app, cx),
        Page::Settings => settings::settings_page(app, cx),
    }
}

/// `App::backdrop` 的页面分发：**只有「材质与光学」页**声明彩色舞台（8 个角色面板需要
/// 彩色内容供玻璃模糊 / 折射），其余三页返回 `None` → 运行时填纯色 `theme.window_bg(dark)`。
///
/// 舞台是 demo 自己的声明式 `Element`（`zstack` + 4 个 `rectangle().fg(..).radius(..).offset(..)`），
/// 渲染在 page 层（玻璃之下、侧栏之下），不是运行时硬编码。
pub fn backdrop(app: &DemoApp, cx: &mut Cx) -> Option<Element> {
    match app.page.get() {
        Page::Materials => {
            let (vw, vh) = cx.viewport();
            Some(materials::materials_backdrop(cx.dark(), vw, vh))
        }
        _ => None,
    }
}

/// 标准窗口外壳的侧栏描述：品牌标题（来自 `app_title`）+ 4 个导航项 + 选中下标。
/// 默认**不声明 footer** —— 侧栏底部保持连续的侧栏玻璃；需要底部固定提示/状态时再自行加
/// `.footer(title, subtitle)`。
///
/// `.active(i)` 让选中胶囊弹簧滑到第 i 行；`.on_select` 只写 `page` State，
/// `body` 重跑后 detail 就换成对应页面。
pub fn sidebar_spec(app: &DemoApp) -> SidebarSpec {
    let active = app.page.get().index();
    let select = |target: Page| {
        let page = app.page.clone();
        move || page.set(target)
    };
    let activity_count = app.activities.get().len();
    let done = app.demos_done.get();
    SidebarSpec::new(app.brand())
        .section_title("导航")
        .item(SidebarItem::new(Icon::Home, "概览").tag(format!("{activity_count} 条")).on_select(select(Page::Overview)))
        .item(SidebarItem::new(Icon::Grid, "组件库").badge(format!("{done}/{}", data::DEMO_GOAL)).on_select(select(Page::Components)))
        .item(SidebarItem::new(Icon::Sparkle, "材质与光学").on_select(select(Page::Materials)))
        .item(SidebarItem::new(Icon::Sliders, "设置").on_select(select(Page::Settings)))
        .active(active)
}

/// 挂在 `window_shell` 根节点上的三个模态浮层：`.sheet` / `.alert` / `.action_sheet`。
/// （`.popover` 与 `.menu` 锚定在组件库页的触发按钮上，见 `components.rs`。）
///
/// 浮层由运行时画在顶层 overlay 层：全视口 scrim 阻断底层、Esc 关闭、Tab 限定在浮层内、
/// 关闭后焦点还原到打开前的节点（见 docs/GLASSUI_DECLARATIVE.md §3.3）。
pub fn with_overlays(root: Element, app: &DemoApp, dark: bool) -> Element {
    let muted_c = muted(dark);

    // ---- Sheet：邀请表单（名称 + 邮箱 + 实时校验；确认后往概览活动列表顶部插一条） ----
    let close_sheet = {
        let open = app.sheet_open.clone();
        move || open.set(false)
    };
    let sheet_open = app.sheet_open.get();
    let sheet_body = {
        let name = app.sheet_name.clone();
        let email = app.sheet_email.clone();
        let open = app.sheet_open.clone();
        let activities = app.activities.clone();
        move || {
            let name_text = name.get();
            let email_text = email.get();
            let validity = data::validate_invite(&name_text, &email_text);
            let can_send = validity.is_ok();
            let hint = match validity {
                Ok(()) => text("✓ 校验通过：名称与邮箱都有效，可以发送邀请").font_size(13.0).fg(GREEN),
                Err(reason) => text(format!("• {reason}（输入有效前「发送邀请」保持禁用）")).font_size(13.0).fg(AMBER),
            };
            let cancel = button("取消").key("sheet-cancel").on_click({
                let open = open.clone();
                move || open.set(false)
            });
            let send = button("发送邀请").icon(Icon::Send).leading(true).style(GlassButtonStyle::Prominent).key("sheet-send").enabled(can_send).on_click_cx({
                let name = name.clone();
                let email = email.clone();
                let open = open.clone();
                let activities = activities.clone();
                move |cx: &mut ActionCx| {
                    // peek() 不订阅：只读当前值，校验失败直接返回（按钮本身也已禁用）。
                    let n = name.peek().trim().to_string();
                    let e = email.peek().trim().to_string();
                    if data::validate_invite(&n, &e).is_err() {
                        return;
                    }
                    activities.update(|list| {
                        data::push_activity(list, Activity { id: 0, icon: Icon::Mail, title: format!("已邀请 {n}"), detail: format!("邀请邮件已发送至 {e}"), time: "刚刚".into(), tone: 0 });
                    });
                    name.set(String::new());
                    email.set(String::new());
                    open.set(false);
                    cx.toast_with(format!("已向 {e} 发送邀请"), ToastOptions::new().kind(ToastKind::Success));
                }
            });
            glass_panel(
                vstack(vec![
                    hstack(vec![
                        icon(Icon::Mail).icon_size(24.0).fg(ACCENT),
                        text("新建邀请").font_size(22.0).font_weight(FontWeight::SemiBold),
                        spacer(),
                        icon_button(Icon::Close).icon_size(16.0).radius(12.0).key("sheet-x").on_click({
                            let open = open.clone();
                            move || open.set(false)
                        }),
                    ])
                    .spacing(8.0)
                    .align(Align::Center),
                    text("Sheet 模态表单：全视口 scrim 阻断底层、Esc 关闭、Tab 只在表单内循环；确认后会在「概览 → 最近活动」顶部新增一条记录。").font_size(13.0).fg(muted_c).wrap(true),
                    text("名称").font_size(13.0).font_weight(FontWeight::Medium).fg(muted_c),
                    text_field(name.clone()).key("sheet-name").placeholder("例如：林小满").focused(true),
                    text("邮箱").font_size(13.0).font_weight(FontWeight::Medium).fg(muted_c),
                    text_field(email.clone()).key("sheet-email").placeholder("name@example.com"),
                    hint,
                    hstack(vec![text("Enter 提交 · Esc 关闭").font_size(13.0).fg(muted_c), spacer(), cancel, send]).spacing(8.0).align(Align::Center),
                ])
                .spacing(10.0),
            )
            .key("invite-sheet")
            .role(GlassSurfaceRole::Modal)
            .radius(18.0)
            .padding(22.0)
            .width(440.0)
        }
    };

    // ---- Alert：确认对话框（Destructive 红色 + Cancel 在中性位；回调通过 flash 弹 Toast） ----
    let close_alert = {
        let open = app.alert_open.clone();
        move || open.set(false)
    };
    let alert_options =
        AlertOptions::new("删除选中的 3 个组件示例？").message("删除后可以在「设置 → 恢复默认」里重新载入全部演示数据。这个确认框是 .alert：Enter 触发默认按钮、Esc 触发 Cancel、Tab 在按钮间循环。").buttons(vec![
            AlertButton::destructive("删除", {
                let flash = app.flash.clone();
                move || flash.set(Some(Flash::success("已删除 3 个示例（Alert 的 Destructive 回调）")))
            }),
            AlertButton::cancel("取消", || {}),
        ]);

    // ---- ActionSheet：底部操作表（非 Cancel 纵向堆叠，Cancel 独立置底） ----
    let close_action = {
        let open = app.action_open.clone();
        move || open.set(false)
    };
    let action_options = ActionSheetOptions::new("分享这个演示").message("底部操作表：按钮是全宽行纵向堆叠，Cancel 独立分组置底；Esc 与点击 Cancel 都会关闭。").buttons(vec![
        AlertButton::new("复制分享链接", {
            let flash = app.flash.clone();
            move || flash.set(Some(Flash::info("分享链接已复制（ActionSheet）")))
        }),
        AlertButton::new("导出为 PNG 截图", {
            let flash = app.flash.clone();
            move || flash.set(Some(Flash::success("已导出 PNG 截图（ActionSheet）")))
        }),
        AlertButton::destructive("删除演示会话", {
            let flash = app.flash.clone();
            move || flash.set(Some(Flash::warning("演示会话已删除（ActionSheet）")))
        }),
        AlertButton::cancel("取消", || {}),
    ]);

    root.sheet(sheet_open, close_sheet, sheet_body).alert(app.alert_open.get(), alert_options, close_alert).action_sheet(app.action_open.get(), action_options, close_action)
}
