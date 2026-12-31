//! 空白最小模板页：`--blank` 启动。约 150 行，作为“画布 + 浮层”类应用（地图、看板、画板）的起点。
//!
//! 结构只有三层：
//! 1. page 层（`begin_d2d(Some(&pool.page))`）：纯色画布 + 任意 raw 图元（这里画了网格与圆环）；
//! 2. glass 阶段：`GlassContext::from_engine` 后放一个 `GlassPanel`；
//! 3. 面板内容闭包（无 active D2D）：一个 `GlassButton` + 一个圆角方形 `GlassIconButton`。
//!
//! 复制本文件改 `draw_canvas` 与面板内容即可；宿主消息循环（含滚轮转发）在 `host.rs`。

use glass_core::{ColorF, GlassSurfaceRole, Rect, ThemeConfig};
use glass_ui::{
    d2d_session, fill_rect, fill_rrect, stroke_rrect, ButtonOptions, FontWeight, GlassButton,
    GlassButtonStyle, GlassContext, GlassIconButton, GlassPanel, GlassPanelOptions, Icon,
    IconButtonOptions, Text,
};
use glass_win::GlassEngine;

const PANEL_W: f32 = 300.0;
const PANEL_H: f32 = 176.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlankControl {
    Button,
    IconButton,
}

#[derive(Debug, Clone, Copy, Default)]
struct BlankHits {
    button: Rect,
    icon_button: Rect,
}

/// 空白模板页的全部业务状态（点击计数、滚轮缩放、hover/press）。
pub struct BlankPage {
    win_w: f32,
    win_h: f32,
    clicks: u32,
    zoom: f32,
    hover: Option<BlankControl>,
    pressed: Option<BlankControl>,
    hits: BlankHits,
}

impl BlankPage {
    pub fn new(win_w: f32, win_h: f32) -> Self {
        Self {
            win_w: win_w.max(1.0),
            win_h: win_h.max(1.0),
            clicks: 0,
            zoom: 1.0,
            hover: None,
            pressed: None,
            hits: BlankHits::default(),
        }
    }

    pub fn set_viewport(&mut self, win_w: f32, win_h: f32) {
        self.win_w = win_w.max(1.0);
        self.win_h = win_h.max(1.0);
    }

    fn hit(&self, x: f32, y: f32) -> Option<BlankControl> {
        if self.hits.button.contains(x, y) {
            Some(BlankControl::Button)
        } else if self.hits.icon_button.contains(x, y) {
            Some(BlankControl::IconButton)
        } else {
            None
        }
    }

    pub fn pointer_down(&mut self, x: f32, y: f32) -> bool {
        let hit = self.hit(x, y);
        self.pressed = hit;
        self.hover = hit;
        true
    }

    pub fn pointer_move(&mut self, x: f32, y: f32) -> bool {
        let hover = self.hit(x, y);
        if hover != self.hover {
            self.hover = hover;
            true
        } else {
            false
        }
    }

    /// 仅当“按下并在同一控件上抬起”时触发；返回是否有状态变化。
    pub fn pointer_up(&mut self, x: f32, y: f32) -> bool {
        let pressed = self.pressed.take();
        let hover = self.hit(x, y);
        self.hover = hover;
        if pressed.is_some() && pressed == hover {
            self.clicks = self.clicks.saturating_add(1);
        }
        true
    }

    /// 由 `host.rs` 的 `WM_MOUSEWHEEL` 转发：`delta` 以 120 为一格（向上为正 = 放大）。
    pub fn on_wheel(&mut self, _x: f32, _y: f32, delta: f32) -> bool {
        if delta == 0.0 || !delta.is_finite() {
            return false;
        }
        self.zoom = (self.zoom * (1.0 + delta * 0.10)).clamp(0.5, 2.0);
        true
    }

    pub fn escape(&mut self) -> bool {
        let had = self.pressed.take().is_some();
        had
    }

    /// 本页没有弹簧动画；返回 `false`（`AppState::step` 仍会因 `dirty` 重绘）。
    pub fn step(&mut self, _dt: f32) -> bool {
        false
    }

    /// 画一帧：画布（page 层 raw）→ blit → `GlassContext::from_engine` → `GlassPanel` 浮层。
    pub fn render(
        &mut self,
        engine: &mut GlassEngine,
        theme: &ThemeConfig,
        dark: bool,
        present: bool,
    ) {
        let (w, h) = (self.win_w, self.win_h);
        let accent = theme.accent_color();
        let bg = theme.window_bg(dark);

        // 1) page 层：画布归页面层所有，这里只放 raw 图元，不放任何玻璃控件。
        engine.clear_backbuffer([bg.r, bg.g, bg.b, 1.0]);
        engine.begin_d2d(Some(&engine.pool.page), Some([bg.r, bg.g, bg.b, 1.0]));
        draw_canvas(engine, theme, dark, accent, w, h, self.zoom);
        engine.end_d2d();
        engine.blit_to_backbuffer(&engine.pool.page, false);

        // 2) glass 阶段：from_engine 完成 Chrome 角色模糊；之后直接调用 GlassPanel。
        let ctx = GlassContext::from_engine(engine, theme, dark, accent);
        let panel = Rect::new((w - PANEL_W - 24.0).max(16.0), 72.0, PANEL_W, PANEL_H);
        let zoom_pct = (self.zoom * 100.0).round();
        let subtitle = format!("画布缩放 {zoom_pct:.0}% · 滚轮由 host.rs 转发到 on_wheel");
        let label = format!("点击计数：{}", self.clicks);
        let hover = self.hover;
        let pressed = self.pressed;
        let hits = &mut self.hits;
        let _ = GlassPanel::draw(
            engine,
            &ctx,
            panel,
            GlassPanelOptions::new()
                .role(GlassSurfaceRole::Popover)
                .radius(22.0)
                .padding(16.0),
            |engine, pctx, content| {
                // 3a) raw 文本：在闭包内自包 d2d_session（闭包本身无 active D2D）。
                d2d_session(engine, |engine| {
                    Text::new("空白模板页 · 画布 + 浮层")
                        .size(14.0)
                        .weight(FontWeight::SemiBold)
                        .color(pctx.txt_primary())
                        .draw(engine, Rect::new(content.x, content.y, content.w, 24.0));
                    Text::new(&subtitle)
                        .size(10.5)
                        .color(pctx.txt_secondary())
                        .draw(
                            engine,
                            Rect::new(content.x, content.y + 26.0, content.w, 16.0),
                        );
                });
                // 3b) 标准玻璃控件：直接调用（GlassButton / GlassIconButton 自己管理 D2D）。
                let button = Rect::new(
                    content.x,
                    content.y + 62.0,
                    (content.w - 48.0).max(60.0),
                    36.0,
                );
                let icon_button = Rect::new(button.right() + 12.0, button.y, 36.0, 36.0);
                hits.button = button;
                hits.icon_button = icon_button;
                let press_scale = |c: BlankControl| {
                    if pressed == Some(c) {
                        0.95
                    } else {
                        1.0
                    }
                };
                let _ = GlassButton::draw_with(
                    engine,
                    pctx,
                    button,
                    ButtonOptions::new(&label)
                        .icon(Icon::Sparkle)
                        .style(GlassButtonStyle::Glass)
                        .hovered(hover == Some(BlankControl::Button))
                        .press_scale(press_scale(BlankControl::Button)),
                );
                // 圆角方形图标按钮：显式 radius + icon_size（默认是圆形/15dp）。
                let _ = GlassIconButton::draw_with(
                    engine,
                    pctx,
                    icon_button,
                    IconButtonOptions::new(Icon::Plus)
                        .radius(10.0)
                        .icon_size(16.0)
                        .hovered(hover == Some(BlankControl::IconButton))
                        .press_scale(press_scale(BlankControl::IconButton)),
                );
            },
        );

        if present {
            engine.present(false);
        }
    }
}

/// 画布（page 层 raw 绘制）：细网格随滚轮缩放 + 一个强调色圆环与圆心。
/// 换成自己的地图路网 / 图表 / 文档绘制即可，全部使用 `fill_rect` / `fill_rrect` / `Text` 等 raw 图元。
fn draw_canvas(
    engine: &GlassEngine,
    theme: &ThemeConfig,
    dark: bool,
    accent: ColorF,
    w: f32,
    h: f32,
    zoom: f32,
) {
    let grid = if dark {
        ColorF::rgba(1.0, 1.0, 1.0, 0.05)
    } else {
        ColorF::rgba(0.0, 0.0, 0.0, 0.035)
    };
    let step = (44.0 * zoom).clamp(18.0, 160.0);
    let mut x = 0.0;
    while x < w {
        fill_rect(engine, Rect::new(x, 0.0, 1.0, h), grid);
        x += step;
    }
    let mut y = 0.0;
    while y < h {
        fill_rect(engine, Rect::new(0.0, y, w, 1.0), grid);
        y += step;
    }
    // 画布主体：一个随缩放变化的圆环 + 圆心点，位于左侧 42% 处。
    let r = (90.0 * zoom).min(h * 0.30);
    let (cx, cy) = (w * 0.42, h * 0.5);
    let ring = Rect::new(cx - r, cy - r, r * 2.0, r * 2.0);
    fill_rrect(engine, ring, r, accent.with_alpha(0.14));
    stroke_rrect(engine, ring, r, accent.with_alpha(0.75), 2.0);
    fill_rrect(
        engine,
        Rect::new(cx - 5.0, cy - 5.0, 10.0, 10.0),
        5.0,
        accent,
    );
    // 画布标题（raw Text 在 page 层内直接绘制）。
    Text::new("空白模板页")
        .size(24.0)
        .weight(FontWeight::Bold)
        .color(theme.text_primary(dark))
        .draw(engine, Rect::new(28.0, 62.0, 420.0, 34.0));
    Text::new("画布 + 一个 GlassPanel + 两个玻璃按钮；复制本文件开始新应用")
        .size(12.0)
        .color(theme.text_secondary(dark))
        .draw(engine, Rect::new(28.0, 98.0, 460.0, 18.0));
}
