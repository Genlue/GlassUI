//! Overlay / keyboard / focus showcase for the declarative runtime:
//! `.menu` (anchored context menu), `.popover` (anchored floating panel), `.sheet` (modal
//! scrim + centered panel), `.tooltip` (500 ms hover label), `Cx::toast` (runtime-timed
//! toast), `Cx::set_dark` (in-app appearance switch), `.focused(true)` / `text_editor`
//! (multi-line editor) and buttons whose trailing icon no longer overlaps the title.
//!
//! CLI (same host flags as `glass-view-demo`, `--key` / `--type` replay in order):
//!   glass-view-overlays --shot ..\glass-view-controls.png
//!   glass-view-overlays --preset menu    --shot ..\glass-view-menu.png
//!   glass-view-overlays --preset popover --shot ..\glass-view-popover.png
//!   glass-view-overlays --preset sheet   --dark --shot ..\glass-view-sheet.png
//!   glass-view-overlays --preset editor  --key T --shot ..\glass-view-toast.png
//!   glass-view-overlays --preset editor  --click <x,y over the send icon> --shot ..\glass-view-tooltip.png
//!   glass-view-overlays --preset editor  --key D --shot ..\glass-view-controls-dark.png
//!
//! Presets: `editor` (default), `menu`, `popover`, `sheet`.

use glass_view::host::{launch, AppOptions};
use glass_view::prelude::*;

const ACCENT: ColorF = ColorF::from_hex(0x4C8DFF);
const MUTED: ColorF = ColorF::rgba(0.42, 0.45, 0.52, 0.95);

struct OverlaysApp {
    menu_open: State<bool>,
    pop_open: State<bool>,
    sheet_open: State<bool>,
    sort_mode: State<usize>,
    filter: State<usize>,
    recipients: State<String>,
    subject: State<String>,
    body: State<String>,
}

impl App for OverlaysApp {
    fn new(cx: &mut AppCx) -> Self {
        let preset = cx.arg_value("--preset").unwrap_or("editor").to_string();
        Self {
            menu_open: cx.use_state(|| preset == "menu"),
            pop_open: cx.use_state(|| preset == "popover"),
            sheet_open: cx.use_state(|| preset == "sheet"),
            sort_mode: cx.use_state(|| 0usize),
            filter: cx.use_state(|| 0usize),
            recipients: cx.use_state(|| "maya.chen@northwind.design".to_string()),
            subject: cx.use_state(|| "Maildesk 三栏工作台 · 上线检查清单".to_string()),
            body: cx.use_state(|| {
                "Maya，你好：\n\n三栏布局的交互稿已更新，请帮忙确认阅读窗格的最小宽度与字号档位。\n\n另外，撰写面板现在可以直接在正文里换行；段落变长时编辑框会自动增高，超出最大高度后在内部滚动。\n\n谢谢！\n周航".to_string()
            }),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        // ---- 排序菜单（.menu 锚定在触发按钮上）----
        let sort_mode = self.sort_mode.get();
        let menu_open = self.menu_open.get();
        let dismiss_menu = {
            let open = self.menu_open.clone();
            move || open.set(false)
        };
        let items = vec![
            MenuItem::new("最新优先")
                .selected(sort_mode == 0)
                .on_select({
                    let m = self.sort_mode.clone();
                    move || m.set(0)
                }),
            MenuItem::new("按发件人 A→Z")
                .selected(sort_mode == 1)
                .on_select({
                    let m = self.sort_mode.clone();
                    move || m.set(1)
                }),
            MenuItem::new("按主题 A→Z")
                .selected(sort_mode == 2)
                .on_select({
                    let m = self.sort_mode.clone();
                    move || m.set(2)
                }),
        ];
        let sort_label = ["最新优先", "按发件人 A→Z", "按主题 A→Z"][sort_mode.min(2)];
        let sort_btn = button(format!("排序：{sort_label}"))
            .trailing_icon(Icon::ChevronDown)
            .key("sort-btn")
            .on_click({
                let open = self.menu_open.clone();
                move || {
                    let next = !open.peek();
                    open.set(next);
                }
            })
            .menu(menu_open, &items, dismiss_menu);

        // ---- 筛选 popover ----
        let pop_open = self.pop_open.get();
        let filter_btn = button("筛选")
            .icon(Icon::Filter)
            .key("filter-btn")
            .on_click({
                let open = self.pop_open.clone();
                move || open.set(!open.peek())
            })
            .popover(
                pop_open,
                PopoverPlacement::Below,
                {
                    let open = self.pop_open.clone();
                    move || open.set(false)
                },
                {
                    let filter = self.filter.clone();
                    let open = self.pop_open.clone();
                    move || {
                        let row = |label: &str, idx: usize| -> Element {
                            let sel = filter.get() == idx;
                            let mut row = text(label.to_string())
                                .font_size(15.0)
                                .fg(if sel { ACCENT } else { ctx_text() })
                                .height(28.0);
                            if sel {
                                row = row.background(ACCENT.with_alpha(0.14), 7.0);
                            }
                            row.padding(6.0).on_click({
                                let f = filter.clone();
                                let o = open.clone();
                                move || {
                                    f.set(idx);
                                    o.set(false);
                                }
                            })
                        };
                        glass_panel(
                            vstack(vec![
                                text("显示范围").font_size(13.0).fg(MUTED),
                                row("全部邮件", 0),
                                row("仅未读", 1),
                                row("仅星标", 2),
                            ])
                            .spacing(4.0)
                            .align(Align::Start),
                        )
                        .key("filter-pop")
                        .role(GlassSurfaceRole::Popover)
                        .radius(12.0)
                        .padding(10.0)
                        .width(180.0)
                    }
                },
            );

        // ---- 撰写 sheet（模态 scrim + 居中面板；打开时收件人自动聚焦）----
        let sheet_open = self.sheet_open.get();
        let compose_btn = button("撰写")
            .style(GlassButtonStyle::Prominent)
            .icon(Icon::Pencil)
            .leading(true)
            .key("compose-btn")
            .on_click({
                let open = self.sheet_open.clone();
                move || open.set(true)
            })
            .sheet(
                sheet_open,
                {
                    let open = self.sheet_open.clone();
                    move || open.set(false)
                },
                {
                    let recipients = self.recipients.clone();
                    let subject = self.subject.clone();
                    let body = self.body.clone();
                    let open = self.sheet_open.clone();
                    move || {
                        let cancel = button("取消").key("sheet-cancel").on_click({
                            let o = open.clone();
                            move || o.set(false)
                        });
                        let send = button("发送")
                            .style(GlassButtonStyle::Prominent)
                            .trailing_icon(Icon::Send)
                            .key("sheet-send")
                            .on_click({
                                let o = open.clone();
                                move || o.set(false)
                            });
                        glass_panel(
                            vstack(vec![
                                hstack(vec![
                                    icon(Icon::Pencil).icon_size(24.0).fg(ACCENT),
                                    text("新邮件")
                                        .font_size(22.0)
                                        .font_weight(FontWeight::Bold),
                                    spacer(),
                                    icon(Icon::More).icon_size(22.0).fg(MUTED),
                                ])
                                .align(Align::Center)
                                .spacing(8.0),
                                text_field(recipients)
                                    .key("sheet-to")
                                    .placeholder("收件人")
                                    .focused(true),
                                text_field(subject)
                                    .key("sheet-subject")
                                    .placeholder("主题"),
                                text_editor(body)
                                    .key("sheet-body")
                                    .placeholder("正文…（Enter 换行，Ctrl+Enter 发送）")
                                    .min_height(150.0)
                                    .max_height(210.0),
                                hstack(vec![
                                    text("Enter 换行 · Ctrl+Enter 发送 · Esc 关闭")
                                        .font_size(13.0)
                                        .fg(MUTED),
                                    spacer(),
                                    cancel,
                                    send,
                                ])
                                .align(Align::Center)
                                .spacing(8.0),
                            ])
                            .spacing(10.0),
                        )
                        .key("compose-sheet")
                        .radius(16.0)
                        .padding(18.0)
                        .width(540.0)
                    }
                },
            );

        // ---- toolbar ----
        let toolbar = glass_panel(
            hstack(vec![
                sort_btn,
                filter_btn,
                compose_btn,
                hstack(vec![icon(Icon::Info).icon_size(22.0).fg(MUTED).tooltip("悬停 500ms 后显示的 Tooltip：排序 / 筛选都锚定在触发按钮上")])
                    .padding(4.0)
                    .key("tip-anchor"),
                text("按 D 切换明暗 · 按 T 弹出 Toast")
                    .font_size(14.0)
                    .fg(MUTED),
                spacer(),
                hstack(vec![icon(Icon::Send).icon_size(24.0).fg(ACCENT).tooltip("发送（Ctrl+Enter）")])
                    .padding(4.0)
                    .key("send-tip"),
                icon(Icon::Archive).icon_size(24.0).fg(MUTED).tooltip("归档"),
                icon(Icon::Paperclip).icon_size(24.0).fg(MUTED).tooltip("添加附件"),
                icon(Icon::MailUnread).icon_size(24.0).fg(ACCENT).tooltip("标记为未读"),
            ])
            .spacing(10.0)
            .align(Align::Center),
        )
        .key("toolbar")
        .role(GlassSurfaceRole::Toolbar)
        .radius(16.0)
        .padding(10.0);

        // ---- main content: edit fields + trailing-icon buttons + icon grid ----
        let icon_button_row = hstack(vec![
            button("回复")
                .icon(Icon::Reply)
                .leading(true)
                .key("reply"),
            button("全部回复")
                .icon(Icon::ReplyAll)
                .leading(true)
                .key("reply-all"),
            button("转发")
                .icon(Icon::Forward)
                .leading(true)
                .key("forward"),
            button("归档")
                .icon(Icon::Archive)
                .leading(true)
                .key("archive"),
            button("未读")
                .icon(Icon::MailUnread)
                .leading(true)
                .key("unread"),
            button("更多操作")
                .trailing_icon(Icon::ChevronDown)
                .key("more-trailing"),
            spacer(),
            icon(Icon::Mail).icon_size(24.0).fg(ACCENT),
            icon(Icon::Send).icon_size(24.0).fg(ACCENT),
            icon(Icon::Reply).icon_size(24.0).fg(MUTED),
            icon(Icon::ReplyAll).icon_size(24.0).fg(MUTED),
            icon(Icon::Forward).icon_size(24.0).fg(MUTED),
            icon(Icon::Archive).icon_size(24.0).fg(MUTED),
            icon(Icon::Paperclip).icon_size(24.0).fg(MUTED),
            icon(Icon::MailUnread).icon_size(24.0).fg(ACCENT),
            icon(Icon::Pencil).icon_size(24.0).fg(MUTED),
        ])
        .spacing(8.0)
        .align(Align::Center);

        let editor_card = card(
            vstack(vec![
                hstack(vec![
                    text("撰写")
                        .font_size(20.0)
                        .font_weight(FontWeight::SemiBold),
                    spacer(),
                    badge("草稿"),
                    icon(Icon::Info).icon_size(22.0).fg(MUTED).tooltip("收件人字段用 .focused(true) 在首帧自动聚焦"),
                ])
                .align(Align::Center)
                .spacing(8.0),
                text_field(self.recipients.clone())
                    .key("to")
                    .placeholder("收件人")
                    .focused(true),
                text_field(self.subject.clone())
                    .key("subject")
                    .placeholder("主题"),
                text_editor(self.body.clone())
                    .key("editor")
                    .placeholder("正文…（Enter 换行，自动换行增高，超过 max_height 后内部滚动）")
                    .min_height(120.0)
                    .max_height(190.0),
                divider(),
                icon_button_row,
            ])
            .spacing(10.0),
        )
        .key("editor-panel")
        .padding(18.0)
        .flex(1.0);

        let main = vstack(vec![toolbar, editor_card, spacer()])
            .padding(20.0)
            .spacing(14.0);

        main
    }

    fn on_key(&mut self, cx: &mut Cx, key: KeyEvent) -> bool {
        match key.vk {
            0x44 => {
                // 'D': in-app light/dark switch.
                let next = !cx.dark();
                cx.set_dark(next);
                true
            }
            0x54 => {
                // 'T': runtime-timed toast.
                cx.toast("已保存草稿 · Toast 由运行时计时，2.4s 后自动消失");
                true
            }
            _ if key.ctrl && key.is_enter() => {
                cx.toast("Ctrl+Enter 已发送（由 App::on_key 消费）");
                true
            }
            _ => false,
        }
    }
}

/// Theme-independent body text colour for a static row label (the row's `.background` tint
/// is what carries the selection; `.fg` picks a readable neutral).
fn ctx_text() -> ColorF {
    ColorF::rgba(0.12, 0.13, 0.16, 0.95)
}

fn main() {
    launch::<OverlaysApp>(AppOptions {
        title: "GlassUI · Overlays / Keyboard".into(),
        width: 1020.0,
        height: 700.0,
        min_width: 820.0,
        min_height: 560.0,
        dark: false,
        ..Default::default()
    });
}
