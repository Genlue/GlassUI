//! P2 polish showcase: `ActionCx` callbacks, rich toasts (`ToastKind` / `ToastOptions` /
//! action button), rich `MenuItem`s (icon / shortcut / selected / disabled / separator) and
//! `text_editor` selection highlight + DirectWrite caret.
//!
//! CLI (same host flags as `glass-view-demo`):
//!   glass-view-polish --preset toast  --click <success> --click <warn> --click <info> --shot ..\glass-view-toast-kinds.png
//!   glass-view-polish --preset menu   --shot ..\glass-view-menu-rich.png
//!   glass-view-polish --preset editor --click <editor> --key Ctrl+A --shot ..\glass-view-editor-selection.png
//!
//! Presets: `toast` (default), `menu`, `editor`.

use glass_view::host::{launch, AppOptions};
use glass_view::prelude::*;

const MUTED: ColorF = ColorF::rgba(0.42, 0.45, 0.52, 0.95);

const EDITOR_TEXT: &str = "Maya，你好：\n\n第三轮打磨已合入：text_editor 现在按换行拆行绘制 accent 半透明选区，并用 DirectWrite 实测前缀宽度定位光标——中英文混排（例如 Maya.chen@northwind.design）也能对齐。\n\n谢谢！\n周航";

struct PolishApp {
    preset: String,
    undo_clicks: State<i32>,
    chosen: State<i32>,
    menu_open: State<bool>,
    editor: State<String>,
}

impl App for PolishApp {
    fn new(cx: &mut AppCx) -> Self {
        let preset = cx.arg_value("--preset").unwrap_or("toast").to_string();
        Self {
            menu_open: cx.use_state(|| preset == "menu"),
            preset,
            undo_clicks: cx.use_state(|| 0),
            chosen: cx.use_state(|| 0),
            editor: cx.use_state(|| EDITOR_TEXT.to_string()),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        match self.preset.as_str() {
            "menu" => self.menu_body(),
            "editor" => self.editor_body(),
            _ => self.toast_body(),
        }
    }
}

impl PolishApp {
    fn toast_body(&self) -> Element {
        let undo = self.undo_clicks.clone();
        let undo2 = self.undo_clicks.clone();
        let undo_count = self.undo_clicks.get();

        let save = button("保存成功")
            .icon(Icon::Check)
            .leading(true)
            .key("t-success")
            .on_click_cx(move |cx: &mut ActionCx| {
                let undo = undo.clone();
                cx.toast_with(
                    "已保存到草稿箱 · 可撤销",
                    ToastOptions::new()
                        .kind(ToastKind::Success)
                        .duration(6.0)
                        .action("撤销", move || undo.update(|v| *v += 1)),
                );
            });
        let warn = button("连接警告")
            .icon(Icon::Warning)
            .leading(true)
            .key("t-warn")
            .on_click_cx(move |cx: &mut ActionCx| {
                let retry = undo2.clone();
                cx.toast_with(
                    "网络连接已断开，正在重试…",
                    ToastOptions::new()
                        .kind(ToastKind::Warning)
                        .duration(6.0)
                        .action("重试", move || retry.update(|v| *v += 10)),
                );
            });
        let info = button("已复制")
            .icon(Icon::Copy)
            .leading(true)
            .key("t-info")
            .on_click_cx(move |cx: &mut ActionCx| {
                cx.toast_with(
                    "已复制到剪贴板",
                    ToastOptions::new()
                        .kind(ToastKind::Info)
                        .duration(6.0),
                );
            });
        let quick = button("默认 Info")
            .key("t-plain")
            .on_click_cx(|cx: &mut ActionCx| {
                cx.toast("默认 Info 样式（2.4s 自动消失）");
            });

        page(
            panel(
                vstack(vec![
                    text("Toast · kind / duration / action")
                    .font_size(16.0)
                    .font_weight(FontWeight::SemiBold),
                text("on_click_cx 在回调内直接调用 cx.toast_with(…)：命令随回调返回立即执行，无需 State 队列。左侧图标随 ToastKind 变化（Info / Success / Warning），右侧 action 可点击并关闭该 toast。")
                    .font_size(12.0)
                    .fg(MUTED)
                    .wrap(true),
                hstack(vec![save, warn, info, quick])
                    .spacing(10.0)
                    .align(Align::Center),
                divider(),
                text(format!("action 回调计数：{undo_count}"))
                .font_size(12.0)
                .fg(MUTED),
            ])
            .spacing(14.0)
            .align(Align::Start),
        )
        .key("toast-panel")
        .radius(16.0)
        .padding(20.0),
        )
    }

    fn menu_body(&self) -> Element {
        let open = self.menu_open.get();
        let toggle = self.menu_open.clone();
        let close = self.menu_open.clone();
        let chosen = self.chosen.clone();
        let c1 = self.chosen.clone();
        let c2 = self.chosen.clone();
        let c3 = self.chosen.clone();
        let c4 = self.chosen.clone();
        let chosen_view = self.chosen.clone();
        let items = vec![
            MenuItem::new("新建邮件")
                .icon(Icon::Pencil)
                .shortcut("Ctrl+N")
                .on_select_cx(move |cx: &mut ActionCx| {
                    c1.set(1);
                    cx.toast_with("已新建邮件", ToastOptions::new().kind(ToastKind::Success));
                }),
            MenuItem::new("标记为已读")
                .icon(Icon::MailUnread)
                .shortcut("Shift+U")
                .on_select(move || c2.set(2)),
            MenuItem::new("复制主题")
                .icon(Icon::Copy)
                .shortcut("Ctrl+C")
                .on_select(move || c3.set(3)),
            MenuItem::separator(),
            MenuItem::new("已归档（当前）")
                .icon(Icon::Archive)
                .selected(true)
                .on_select(move || c4.set(4)),
            MenuItem::new("移至废纸篓…")
                .icon(Icon::Trash)
                .shortcut("Del")
                .disabled(true),
            MenuItem::new("设置…")
                .icon(Icon::Gear)
                .shortcut("Ctrl+,")
                .on_select(move || chosen.set(7)),
        ];
        let trigger = button("更多操作")
            .trailing_icon(Icon::ChevronDown)
            .key("menu-trigger")
            .on_click(move || {
                let next = !toggle.peek();
                toggle.set(next);
            })
            .menu(open, &items, move || close.set(false));

        let current = chosen_view.get();
        page(
            panel(
                vstack(vec![
                    text("MenuItem · icon / shortcut / separator / disabled")
                    .font_size(16.0)
                    .font_weight(FontWeight::SemiBold),
                text("菜单宽度按列自适应：左侧 ✓ 槽 + 图标列，中间标签，右侧灰色快捷键；分隔线行高 9dp；禁用行变灰、不可点、↑↓ 跳过。点击菜单项可触发 on_select_cx 弹出 toast。")
                    .font_size(12.0)
                    .fg(MUTED)
                    .wrap(true),
                hstack(vec![trigger])
                    .spacing(10.0)
                    .align(Align::Center),
                divider(),
                text(format!("最近选择：{}", if current == 0 { "—".to_string() } else { current.to_string() }))
                    .font_size(12.0)
                    .fg(MUTED),
            ])
            .spacing(14.0)
            .align(Align::Start),
        )
        .key("menu-panel")
        .radius(16.0)
        .padding(20.0),
        )
    }

    fn editor_body(&self) -> Element {
        page(
            panel(
                vstack(vec![
                    hstack(vec![
                        text("text_editor · 选区高亮与精确光标")
                        .font_size(16.0)
                        .font_weight(FontWeight::SemiBold),
                    spacer(),
                    badge("DirectWrite"),
                ])
                .spacing(8.0)
                .align(Align::Center),
                text("按下 Ctrl+A 全选（或 Shift+方向键扩展选区）：选区在硬换行与自动折行处按行拆分为 accent 半透明圆角块；光标 x 由光标所在段落前缀的 DirectWrite 实测宽度得出，中文与 Latin 混排不再漂移。")
                    .font_size(12.0)
                    .fg(MUTED)
                    .wrap(true),
                text_editor(self.editor.clone())
                    .key("editor")
                    .placeholder("写点什么…")
                    .min_height(180.0)
                    .max_height(300.0),
                text("双击文字可按词选中（中文连续字 / 英文单词）；Esc 取消焦点。")
                    .font_size(11.5)
                    .fg(MUTED),
            ])
            .spacing(12.0)
            .align(Align::Stretch),
        )
        .key("editor-panel")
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
    launch::<PolishApp>(AppOptions {
        title: "GlassUI · P2 Polish".into(),
        width: 900.0,
        height: 620.0,
        min_width: 640.0,
        min_height: 420.0,
        dark: false,
        ..Default::default()
    });
}
