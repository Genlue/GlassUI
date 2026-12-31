//! Showcase for the "§7 limits" batch: precise text caret / drag selection / word select,
//! `.alert` dialogs, horizontal + thumb-draggable scroll views, node-level `.dark(true)`
//! glass material and queued toasts.
//!
//! CLI (same host flags as `glass-view-demo`, plus `--drag x1,y1,x2,y2` and `--dblclick x,y`):
//!   glass-view-limits --preset text   --click <single field> --type X --shot ..\glass-view-limits-text.png
//!   glass-view-limits --preset text   --drag <editor> --click <other> --shot ..\glass-view-limits-selection.png
//!   glass-view-limits --preset alert  --shot ..\glass-view-limits-alert.png
//!   glass-view-limits --preset scroll --drag <h thumb> --shot ..\glass-view-limits-scroll.png
//!   glass-view-limits --preset dark   --shot ..\glass-view-limits-dark.png
//!   glass-view-limits --preset toast  --click <burst> --shot ..\glass-view-limits-toast.png
//!
//! Presets: `text` (default), `alert`, `scroll`, `dark`, `toast`.

use glass_view::host::{launch, AppOptions};
use glass_view::prelude::*;

const MUTED: ColorF = ColorF::rgba(0.42, 0.45, 0.52, 0.95);

const EDITOR_TEXT: &str = "Maya，你好：\n\n按住鼠标从第一行拖到下一行即可跨行选区；点击任意字符间隙精确定位光标，双击按词选中（中文单字成词 / 英文单词）。\n\n谢谢！\n周航";

struct LimitsApp {
    preset: String,
    single: State<String>,
    drag_field: State<String>,
    editor: State<String>,
    alert_open: State<bool>,
    alert_log: State<String>,
    sheet_open: State<bool>,
    search_q: State<String>,
    dark_field: State<String>,
    dark_toggle: State<bool>,
    toast_note: State<String>,
}

impl App for LimitsApp {
    fn new(cx: &mut AppCx) -> Self {
        let preset = cx.arg_value("--preset").unwrap_or("text").to_string();
        Self {
            alert_open: cx.use_state(|| preset == "alert"),
            sheet_open: cx.use_state(|| preset == "actionsheet"),
            search_q: cx.use_state(|| {
                "季度复盘 · Q4 设计系统与声明式运行时回归清单检索关键字".to_string()
            }),
            single: cx.use_state(|| "上海周末".to_string()),
            drag_field: cx.use_state(|| "hello world · 中文abc".to_string()),
            editor: cx.use_state(|| EDITOR_TEXT.to_string()),
            alert_log: cx.use_state(String::new),
            dark_field: cx.use_state(|| "深色输入框".to_string()),
            dark_toggle: cx.use_state(|| true),
            toast_note: cx.use_state(String::new),
            preset,
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        match self.preset.as_str() {
            "alert" => self.alert_body(),
            "actionsheet" => self.actionsheet_body(),
            "search" => self.search_body(),
            "scroll" => self.scroll_body(),
            "dark" => self.dark_body(),
            "toast" => self.toast_body(),
            _ => self.text_body(),
        }
    }
}

impl LimitsApp {
    fn text_body(&self) -> Element {
        page(
            panel(
                vstack(vec![
                    text("精确文本落点 · 拖选 · 双击选词")
                        .font_size(16.0)
                        .font_weight(FontWeight::SemiBold),
                    text("单击单行输入框任意位置：光标落到真实度量（DirectWrite hit test）的字符间隙；按下拖动扩选，双击选词（CJK 单字成词、Latin/数字成串），选区在失焦后仍以较淡 accent 绘制。")
                        .font_size(12.0)
                        .fg(MUTED)
                        .wrap(true),
                    text("单行 text_field（点击「上海|周末」后输入 X）")
                        .font_size(11.5)
                        .fg(MUTED),
                    text_field(self.single.clone()).key("single").width(360.0),
                    text("text_editor（按下拖选跨行高亮，失焦保留）")
                        .font_size(11.5)
                        .fg(MUTED),
                    text_editor(self.editor.clone())
                        .key("editor")
                        .width(560.0)
                        .height(150.0),
                    hstack(vec![button("其他控件").key("other"), text_field(self.drag_field.clone()).key("drag").width(260.0)])
                        .spacing(12.0)
                        .align(Align::Center),
                ])
                .spacing(10.0)
                .align(Align::Start),
            )
            .key("text-panel")
            .radius(16.0)
            .padding(20.0),
        )
    }

    fn alert_body(&self) -> Element {
        let open = self.alert_open.get();
        let dismiss = self.alert_open.clone();
        let log = self.alert_log.clone();
        let log2 = self.alert_log.clone();
        let log3 = self.alert_log.clone();
        let l1 = log.clone();
        let options = AlertOptions::new("删除草稿？")
            .message("「Q4 复盘 · 初稿」将被移到废纸篓。此操作无法撤销。")
            .buttons(vec![
                AlertButton::destructive("删除草稿", move || {
                    let l = l1.clone();
                    let s = "删除草稿";
                    l.update(|v| *v = s.to_string());
                }),
                AlertButton::cancel("取消", move || {
                    let l = log2.clone();
                    l.update(|v| *v = "取消".to_string());
                }),
                AlertButton::new("保留", move || {
                    let l = log3.clone();
                    l.update(|v| *v = "保留".to_string());
                }),
            ]);
        let log_text = self.alert_log.get();
        page(
            vstack(vec![
                panel(
                    vstack(vec![
                        text("Alert · 模态对话框")
                            .font_size(16.0)
                            .font_weight(FontWeight::SemiBold),
                        text("scrim + 居中玻璃面板：标题 / 说明 / 按钮（取消在左，破坏性红色，默认强调色）。Esc = 取消，Enter = 默认按钮（保留），Tab 在按钮间循环且不逃出对话框，关闭后焦点还原。")
                            .font_size(12.0)
                            .fg(MUTED)
                            .wrap(true),
                        hstack(vec![
                            button("打开 Alert")
                                .key("open-alert")
                                .on_click({
                                    let o = self.alert_open.clone();
                                    move || o.set(true)
                                }),
                            text(if log_text.is_empty() {
                                "最近操作：—".to_string()
                            } else {
                                format!("最近操作：{log_text}")
                            })
                            .font_size(12.0)
                            .fg(MUTED),
                        ])
                        .spacing(12.0)
                        .align(Align::Center),
                    ])
                    .spacing(12.0)
                    .align(Align::Start),
                )
                .key("alert-panel")
                .radius(16.0)
                .padding(20.0),
            ])
            .alert(open, options, move || {
                log.update(|v| {
                    if v.is_empty() {
                        *v = "关闭".to_string();
                    }
                });
                dismiss.set(false);
            }),
        )
    }

    fn search_body(&self) -> Element {
        page(
            panel(
                vstack(vec![
                    text("search_field 长文本横向滚动")
                        .font_size(16.0)
                        .font_weight(FontWeight::SemiBold),
                    text("文本超出文本区时按光标位置水平滚动：光标始终可见，文字裁剪在文本区内（leading 搜索图标、placeholder 与清除按钮位置不变）；点击 / 拖选按同一滚动偏移换算。点击搜索框后按 End 或继续输入即可看到滚动后的末尾文本。")
                        .font_size(12.0)
                        .fg(MUTED)
                        .wrap(true),
                    search_field(self.search_q.clone())
                        .key("search")
                        .width(320.0),
                    text("点击搜索框 → 按 End（光标到末尾，文本左移，光标停在右缘内 2dp）")
                        .font_size(11.5)
                        .fg(MUTED),
                ])
                .spacing(10.0)
                .align(Align::Start),
            )
            .key("search-panel")
            .radius(16.0)
            .padding(20.0),
        )
    }

    fn actionsheet_body(&self) -> Element {
        let open = self.sheet_open.get();
        let dismiss = self.sheet_open.clone();
        let log = self.alert_log.clone();
        let opener = self.sheet_open.clone();
        let mk = |name: &'static str, log: State<String>| {
            move || log.update(|v| *v = name.to_string())
        };
        let options = AlertOptions::new("更多操作")
            .message("选择要对此项目执行的操作。")
            .buttons(vec![
                AlertButton::new("收藏", mk("收藏", self.alert_log.clone())),
                AlertButton::new("分享", mk("分享", self.alert_log.clone())),
                AlertButton::destructive("删除", mk("删除", self.alert_log.clone())),
                AlertButton::cancel("取消", mk("取消", self.alert_log.clone())),
            ]);
        let open_cb = opener.clone();
        page(
            vstack(vec![panel(
                vstack(vec![
                    text("Action Sheet · 底部操作表")
                        .font_size(16.0)
                        .font_weight(FontWeight::SemiBold),
                    text("底部居中的玻璃面板：顶部标题 / 说明，下方纵向堆叠的全宽按钮，Cancel 独立分组置于最底；Esc = 取消、Enter = 默认按钮、Tab 在按钮间循环（焦点陷阱），关闭后焦点还原。")
                        .font_size(12.0)
                        .fg(MUTED)
                        .wrap(true),
                    hstack(vec![
                        button("打开 Action Sheet")
                            .key("open-sheet")
                            .on_click(move || open_cb.set(true)),
                        text(if log.peek().is_empty() {
                            "最近操作：—".to_string()
                        } else {
                            format!("最近操作：{}", log.peek())
                        })
                        .font_size(12.0)
                        .fg(MUTED),
                    ])
                    .spacing(12.0)
                    .align(Align::Center),
                ])
                .spacing(12.0)
                .align(Align::Start),
            )
            .key("sheet-panel")
            .radius(16.0)
            .padding(20.0)])
            .action_sheet(open, options, move || {
                log.update(|v| {
                    if v.is_empty() {
                        *v = "关闭".to_string();
                    }
                });
                dismiss.set(false);
            }),
        )
    }

    fn scroll_body(&self) -> Element {
        let cards: Vec<Element> = (0..8)
            .map(|i| {
                card(
                    vstack(vec![
                        text(format!("卡片 {}", i + 1))
                            .font_size(13.0)
                            .font_weight(FontWeight::SemiBold),
                        text("横向滚动 · 底部 thumb 可拖")
                            .font_size(10.5)
                            .fg(MUTED),
                    ])
                    .spacing(4.0)
                    .align(Align::Start),
                )
                .key(format!("hcard{i}"))
                .frame(132.0, 58.0)
                .padding(10.0)
            })
            .collect();
        let rows: Vec<Element> = (0..8)
            .map(|i| {
                rectangle()
                    .key(format!("vrow{i}"))
                    .height(28.0)
                    .radius(6.0)
                    .fg(ColorF::rgba(0.30, 0.48, 0.95, 0.16))
            })
            .collect();
        page(
            panel(
                vstack(vec![
                    text("横向滚动 scroll_view")
                        .font_size(16.0)
                        .font_weight(FontWeight::SemiBold),
                    text("scroll_view(child).horizontal(true)：内容固有宽 8×132 + 间距 > 视口时出现底部 overlay 横向滚动条；thumb 热区 12dp 可拖，wheel_xy(dx) / Shift+滚轮也可滚动。")
                        .font_size(12.0)
                        .fg(MUTED)
                        .wrap(true),
                    scroll_view(hstack(cards).spacing(12.0))
                        .key("hs")
                        .horizontal(true)
                        .frame(560.0, 74.0),
                    text("纵向滚动（thumb 拖拽高亮加粗，拖动不触发内容点击）")
                        .font_size(11.5)
                        .fg(MUTED),
                    scroll_view(vstack(rows).spacing(6.0))
                        .key("vs")
                        .frame(260.0, 104.0),
                ])
                .spacing(10.0)
                .align(Align::Start),
            )
            .key("scroll-panel")
            .radius(16.0)
            .padding(20.0),
        )
    }

    fn dark_body(&self) -> Element {
        page(
            vstack(vec![
                panel(
                    vstack(vec![
                        text("浅色窗口 · 普通面板")
                            .font_size(16.0)
                            .font_weight(FontWeight::SemiBold),
                        text("全局为浅色外观；下面的卡片使用 .dark(true)，其玻璃材质、tint、文字与阴影都按局部 is_dark 重新解析。")
                            .font_size(12.0)
                            .fg(MUTED)
                            .wrap(true),
                    ])
                    .spacing(8.0)
                    .align(Align::Start),
                )
                .key("lightcard")
                .radius(16.0)
                .padding(18.0)
                .width(620.0),
                panel(
                    vstack(vec![
                        text("局部 .dark(true) 深色玻璃卡片")
                            .font_size(16.0)
                            .font_weight(FontWeight::SemiBold),
                        text("Panel / Button / Toggle / TextField 全部使用深色材质与深色文本，阴影同样按局部明暗绘制；挂在 dark 节点上的浮层也继承该外观。")
                            .font_size(12.0)
                            .wrap(true),
                        hstack(vec![
                            button("主要按钮").key("dbtn-prominent").style(GlassButtonStyle::Prominent),
                            button("玻璃按钮").key("dbtn-glass"),
                            button("警示").key("dbtn-destructive").style(GlassButtonStyle::Destructive),
                            toggle(self.dark_toggle.clone()).key("dtoggle"),
                        ])
                        .spacing(10.0)
                        .align(Align::Center),
                        hstack(vec![
                            text_field(self.dark_field.clone()).key("dfield").width(220.0),
                            hstack(vec![
                                text("嵌套 .dark(false)：" ).font_size(12.0),
                                button("浅色按钮").key("nested-btn"),
                            ])
                            .spacing(8.0)
                            .align(Align::Center)
                            .dark(false),
                        ])
                        .spacing(14.0)
                        .align(Align::Center),
                    ])
                    .spacing(12.0)
                    .align(Align::Start),
                )
                .key("darkcard")
                .dark(true)
                .radius(18.0)
                .padding(20.0)
                .width(620.0),
            ])
            .spacing(16.0)
            .align(Align::Start),
        )
    }

    fn toast_body(&self) -> Element {
        let note = self.toast_note.get();
        page(
            panel(
                vstack(vec![
                    text("Toast 排队（最多 3 条可见）")
                        .font_size(16.0)
                        .font_weight(FontWeight::SemiBold),
                    text("一次触发 5 条 toast：同时只显示 3 条（默认上限，可用 Runtime::set_toast_max_visible 配置），其余 2 条按 FIFO 排队，在可见 toast 到期后依次滑入；toast 始终非模态，不抢焦点、不阻挡点击。")
                        .font_size(12.0)
                        .fg(MUTED)
                        .wrap(true),
                    hstack(vec![
                        button("一次弹出 5 条 toast")
                            .key("burst")
                            .on_click_cx(|cx: &mut ActionCx| {
                                for i in 1..=5 {
                                    cx.toast_with(
                                        format!("通知 {i} / 5 · 超出 3 条进入队列"),
                                        ToastOptions::new()
                                            .kind(match i % 3 {
                                                1 => ToastKind::Success,
                                                2 => ToastKind::Info,
                                                _ => ToastKind::Warning,
                                            })
                                            .duration(8.0),
                                    );
                                }
                            }),
                        text(if note.is_empty() {
                            "点击左侧按钮：3 条可见 + 2 条排队".to_string()
                        } else {
                            note.clone()
                        })
                        .font_size(12.0)
                        .fg(MUTED),
                    ])
                    .spacing(12.0)
                    .align(Align::Center),
                ])
                .spacing(12.0)
                .align(Align::Start),
            )
            .key("toast-panel")
            .radius(16.0)
            .padding(20.0),
        )
    }
}

/// Padded page root (the root stack fills the viewport; the panel keeps its intrinsic size).
fn page(el: Element) -> Element {
    vstack(vec![el]).padding(28.0).spacing(12.0)
}

fn main() {
    launch::<LimitsApp>(AppOptions {
        title: "GlassUI · Limits Batch".into(),
        width: 900.0,
        height: 660.0,
        min_width: 640.0,
        min_height: 420.0,
        dark: false,
        ..Default::default()
    });
}
