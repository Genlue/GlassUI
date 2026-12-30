//! Verbatim port of `Walifun/Smooth-U`:
//! - `crates/compose/src/glass.rs` (`Glass`, `GlassStyle`, `Pane`, `pop_in`, `pop_out`, `put`, `drive`, `fade`, `zoom`, `go`, `scale`)
//! - `crates/compose/src/glass/liquid.rs` (`THICK`, `SPREADING`, `GATHERING`, `POURED`, `PRESSED`, `BULGE`, `FAR`, `FLEX`, `FULL`, `LIMBER`, `SQUASH`, `stretch`, `swell`, `bend`, `drop_at`, `launch`, `spin`)
//! - `crates/compose/src/glass/optical.rs` (`Lens`, `canvas`, `draw_lens`, `update_wall`, `tune`)
//! - `crates/shapes/src/color.rs` (`Palette::liquid`)
//!
//! Uses `CompositionRoundedRectangleGeometry` + `CompositionGeometricClip` so CornerRadius
//! animates cleanly on Windows 11, and exact `Matrix4x4.CreateFromTranslation` / `CreateFromScale`.

use super::gpu::{Bitmap, GpuLens, Liquid, LiquidGpu, Shape};
use super::motion::{Animated, Spring};
use glass_core::{AppleGlassEdgeParams, ColorF, Rect};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Foundation::{IReference, PropertyValue, TimeSpan};
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

pub fn ui_color(c: ColorF) -> windows::UI::Color {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    windows::UI::Color {
        A: q(c.a),
        R: q(c.r),
        G: q(c.g),
        B: q(c.b),
    }
}

pub fn single(v: f32) -> Result<IReference<f32>> {
    PropertyValue::CreateSingle(v)?.cast()
}

pub fn span(d: Duration) -> TimeSpan {
    TimeSpan {
        Duration: (d.as_nanos() / 100) as i64,
    }
}

/// Verbatim `Palette::liquid` subset from `Smooth-U/crates/shapes/src/color.rs`.
#[derive(Clone, Copy, Debug)]
pub struct SmoothPalette {
    pub dark: bool,
    /// Final vertical gradient stops painted over the lens (`top`, `bottom`), RGB + alpha.
    pub tint: (ColorF, ColorF),
    pub solid: ColorF,
    pub rim: (ColorF, ColorF),
}

impl SmoothPalette {
    /// Verbatim Smooth-U palette: fixed `#14171C → #0D0F14` veil in dark, pure white in light.
    pub fn liquid(dark: bool, strength: f32) -> Self {
        let strength = strength.clamp(0.0, 1.0) * if dark { 0.42 } else { 0.38 };
        let deep = strength + 0.06 * strength;
        let (tint, solid) = if dark {
            (
                (
                    ColorF::rgba(0.08, 0.09, 0.11, strength * 0.62),
                    ColorF::rgba(0.05, 0.06, 0.08, deep * 0.66),
                ),
                ColorF::from_hex(0x141416),
            )
        } else {
            (
                (
                    ColorF::WHITE.with_alpha(strength * 0.50),
                    ColorF::WHITE.with_alpha(deep * 0.44),
                ),
                ColorF::from_hex(0xF6F6F7),
            )
        };
        Self {
            dark,
            tint,
            solid,
            rim: Self::rim(dark),
        }
    }

    /// Palette whose veil uses a resolved `GlassSurfaceRole` mask color (RGB + alpha) 1:1,
    /// e.g. `ResolvedGlassSurface::tint_color` (defaults: white in light, black in dark).
    /// Alpha `1.0` yields a fully opaque veil — no hidden scaling.
    pub fn tinted(dark: bool, tint: ColorF) -> Self {
        let a = tint.a.clamp(0.0, 1.0);
        let c = ColorF::rgb(tint.r, tint.g, tint.b);
        Self {
            dark,
            tint: (c.with_alpha(a), c.with_alpha(a)),
            solid: c,
            rim: Self::rim(dark),
        }
    }

    fn rim(dark: bool) -> (ColorF, ColorF) {
        let a = if dark { 0.43 } else { 0.475 };
        (ColorF::WHITE.with_alpha(a), ColorF::WHITE.with_alpha(a * 0.3))
    }
}

// Verbatim constants from `glass/liquid.rs`
const THICK: Spring = Spring::new(9.0, 0.72);
const SPREADING: [f32; 5] = [1.3, 1.0, 1.3, 0.95, 0.8];
const GATHERING: [f32; 5] = [0.95, 1.25, 0.95, 1.25, 1.0];
const POURED: f32 = 0.85;
const PRESSED: f32 = 0.55;
const BULGE: (f32, f32) = (0.2, 80.0);
const FAR: f32 = 30.0;
const DROP: (f32, f32, f32) = (0.3, 26.0, 110.0);
const FLEX: (f32, f32, f32) = (30.0, 0.03, 0.07);
const FULL: f32 = 160.0;
const LIMBER: (f32, f32) = (0.62, 0.7);
const SQUASH: f32 = 0.04;

/// Verbatim `stretch()` from `Smooth-U/crates/compose/src/glass/liquid.rs`.
fn stretch([w, h]: [f32; 2], to: (f32, f32), unit: f32) -> f32 {
    let long = [to.0, to.1, to.0 - w, to.1 - h].into_iter().fold(1.0, f32::max);
    let most = if h.abs() > w.abs() { -h } else { w };
    (FLEX.0 * unit / long).clamp(FLEX.1, FLEX.2) * (most / (FULL * unit)).clamp(-1.0, 1.0)
}

fn launch(
    props: &CompositionPropertySet,
    name: &HSTRING,
    a: &mut Animated,
    target: f32,
    s: Spring,
    push: f32,
    now: Instant,
) -> Result<()> {
    let from = a.value(now);
    a.go(now, target, Some(s));
    let v = a.push(push);
    if a.settled(now) {
        return Ok(());
    }
    spin(&props.Compositor()?, props, name, s, (from, v, target))
}

fn spin(
    c: &Compositor,
    props: &CompositionPropertySet,
    name: &HSTRING,
    s: Spring,
    (from, v, target): (f32, f32, f32),
) -> Result<()> {
    let x = c.CreateSpringScalarAnimation()?;
    x.SetDampingRatio(s.zeta)?;
    x.SetPeriod(span(s.period()))?;
    x.SetInitialValue(&single(from)?)?;
    x.SetInitialVelocity(v)?;
    x.SetFinalValue(&single(target)?)?;
    props.StartAnimation(name, &x)
}

struct Lens {
    visual: SpriteVisual,
    gpu: GpuLens,
    wall: Rc<Bitmap>,
    scale: f32,
    dark: bool,
    params: Liquid,
    canvas: Rect,
    last: Option<(Shape, Liquid, Rect)>,
}

impl Lens {
    fn new(owner: &SmoothGlass, params: Liquid, wall: Rc<Bitmap>, scale: f32, dark: bool) -> Result<Self> {
        let gpu_dev = LiquidGpu::shared().ok_or_else(Error::empty)?;
        let gpu = GpuLens::new(&owner.compositor, gpu_dev, 4, 4)?;
        let visual = gpu.visual.clone();
        // Verbatim Smooth-U inverse-scale expression: pin background pixels to screen space!
        visual.StartAnimation(
            h!("CenterPoint"),
            &owner.expr(h!("Vector3(g.px - this.Target.Offset.X, g.py - this.Target.Offset.Y, 0)"))?,
        )?;
        visual.StartAnimation(
            h!("Scale"),
            &owner.expr(h!("Vector3(1 / Max(0.1, 1 + g.f), 1 / Max(0.1, 1 - g.f), 1)"))?,
        )?;
        owner
            .backdrop
            .Parent()?
            .Children()?
            .InsertAbove(&visual, &owner.backdrop)?;
        Ok(Self {
            visual,
            gpu,
            wall,
            scale,
            dark,
            params,
            canvas: Rect::default(),
            last: None,
        })
    }
}

/// Verbatim `canvas()` from `Smooth-U/crates/compose/src/glass/optical.rs`.
fn canvas(previous: Rect, current: Rect, goal: Rect, moving: bool) -> Rect {
    let left = current.x.min(goal.x);
    let top = current.y.min(goal.y);
    let right = current.right().max(goal.right());
    let bottom = current.bottom().max(goal.bottom());
    let inside = previous.x <= left
        && previous.y <= top
        && previous.right() >= right
        && previous.bottom() >= bottom;
    if inside && (moving || previous.w * previous.h <= 2.0 * goal.w.max(8.) * goal.h.max(8.)) {
        return previous;
    }
    let pad = |n: f32| {
        if moving {
            (n * 0.095).ceil() + 5.
        } else {
            (n * 0.04).ceil() + 2.
        }
    };
    let (dx, dy) = (pad(right - left), pad(bottom - top));
    Rect::new(
        left.floor() - dx,
        top.floor() - dy,
        right.ceil() - left.floor() + 2. * dx,
        bottom.ceil() - top.floor() + 2. * dy,
    )
}

#[derive(Clone)]
pub struct Pane {
    pub content: ContainerVisual,
    pub above: ContainerVisual,
}

const NAMES: [&HSTRING; 5] = [h!("px"), h!("py"), h!("w"), h!("h"), h!("r")];

/// Verbatim port of `Smooth-U`'s `Glass` composition object.
pub struct SmoothGlass {
    pub compositor: Compositor,
    pub root: ContainerVisual,
    props: CompositionPropertySet,
    backdrop: SpriteVisual,
    tint: SpriteVisual,
    rim: ShapeVisual,
    pub own: Pane,
    overlay_size: Cell<(f32, f32)>,
    lens: RefCell<Option<Lens>>,
    anchor: Cell<(f32, f32)>,
    values: RefCell<[Animated; 5]>,
    visible: Cell<bool>,
    pressed: Cell<bool>,
    fade_until: Cell<Option<Instant>>,
    unit: Cell<f32>,
    thick: RefCell<Animated>,
    flex: RefCell<Animated>,
    limber: Cell<f32>,
}

impl SmoothGlass {
    pub fn new(compositor: &Compositor, overlay: (f32, f32)) -> Result<Self> {
        let c = compositor;
        let props = c.CreatePropertySet()?;
        for n in NAMES.iter().chain(&[h!("ax"), h!("ay")]) {
            props.InsertScalar(n, 0.0)?;
        }
        props.InsertScalar(h!("k"), 1.0)?;
        props.InsertVector2(h!("goal"), Vector2::default())?;
        props.InsertScalar(h!("f"), 0.0)?;
        let expr = |e: &HSTRING| -> Result<ExpressionAnimation> {
            let x = c.CreateExpressionAnimationWithExpression(e)?;
            x.SetReferenceParameter(h!("g"), &props)?;
            Ok(x)
        };
        let pos3 = expr(h!("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay, 0)"))?;
        let size = expr(h!("Vector2(g.w, g.h)"))?;

        let root = c.CreateContainerVisual()?;
        let body = c.CreateContainerVisual()?;
        body.SetSize(Vector2 {
            X: overlay.0,
            Y: overlay.1,
        })?;

        // Rounded geometric clip natively animatable on Windows 11 DWM thread!
        let geom = c.CreateRoundedRectangleGeometry()?;
        geom.StartAnimation(h!("Offset"), &expr(h!("Vector2(g.px - g.w * g.ax, g.py - g.h * g.ay)"))?)?;
        geom.StartAnimation(h!("Size"), &expr(h!("Vector2(Max(g.w, 0), Max(g.h, 0))"))?)?;
        geom.StartAnimation(
            h!("CornerRadius"),
            &expr(h!("Vector2(Max(Min(g.r, Min(g.w, g.h) / 2), 0), Max(Min(g.r, Min(g.w, g.h) / 2), 0))"))?,
        )?;
        let clip = c.CreateGeometricClipWithGeometry(&geom)?;
        body.SetClip(&clip)?;

        let backdrop = c.CreateSpriteVisual()?;
        let tint = c.CreateSpriteVisual()?;
        for v in [&backdrop, &tint] {
            v.StartAnimation(h!("Offset"), &pos3)?;
            v.StartAnimation(h!("Size"), &size)?;
            body.Children()?.InsertAtTop(v)?;
        }
        let own = Pane {
            content: c.CreateContainerVisual()?,
            above: c.CreateContainerVisual()?,
        };
        body.Children()?.InsertAtTop(&own.content)?;

        let rim = c.CreateShapeVisual()?;
        rim.SetSize(Vector2 {
            X: overlay.0,
            Y: overlay.1,
        })?;
        let line = c.CreateRoundedRectangleGeometry()?;
        line.StartAnimation(h!("Offset"), &expr(h!("Vector2(g.px - g.w * g.ax + 0.5, g.py - g.h * g.ay + 0.5)"))?)?;
        line.StartAnimation(h!("Size"), &expr(h!("Vector2(Max(g.w - 1, 0), Max(g.h - 1, 0))"))?)?;
        line.StartAnimation(
            h!("CornerRadius"),
            &expr(h!("Vector2(Max(Min(g.r, Min(g.w, g.h) / 2) - 0.5, 0), Max(Min(g.r, Min(g.w, g.h) / 2) - 0.5, 0))"))?,
        )?;
        let shape = c.CreateSpriteShapeWithGeometry(&line)?;
        shape.SetStrokeThickness(1.0)?;
        rim.Shapes()?.Append(&shape)?;

        let kids = root.Children()?;
        kids.InsertAtTop(&body)?;
        kids.InsertAtTop(&rim)?;
        kids.InsertAtTop(&own.above)?;

        // VERBATIM Smooth-U elastic TransformMatrix expression!
        root.StartAnimation(
            h!("TransformMatrix"),
            &expr(h!("Matrix4x4.CreateFromTranslation(Vector3(-g.px, -g.py, 0)) * Matrix4x4.CreateFromScale(Vector3(1 + g.f, 1 - g.f, 1)) * Matrix4x4.CreateFromTranslation(Vector3(g.px, g.py, 0))"))?,
        )?;
        root.SetIsVisible(false)?;

        Ok(Self {
            compositor: c.clone(),
            root,
            props,
            backdrop,
            tint,
            rim,
            own,
            overlay_size: Cell::new(overlay),
            lens: RefCell::new(None),
            anchor: Cell::new((0.0, 0.0)),
            values: RefCell::new([Animated::new(0.0); 5]),
            visible: Cell::new(false),
            pressed: Cell::new(false),
            fade_until: Cell::new(None),
            unit: Cell::new(0.0),
            thick: RefCell::new(Animated::new(1.0)),
            flex: RefCell::new(Animated::new(0.0)),
            limber: Cell::new(1.0),
        })
    }

    fn expr(&self, e: &HSTRING) -> Result<ExpressionAnimation> {
        let x = self.compositor.CreateExpressionAnimationWithExpression(e)?;
        x.SetReferenceParameter(h!("g"), &self.props)?;
        Ok(x)
    }

    pub fn style(
        &self,
        params: Liquid,
        wall: Rc<Bitmap>,
        scale: f32,
        flex: f32,
        p: &SmoothPalette,
    ) -> Result<()> {
        let c = &self.compositor;
        self.unit.set(if flex > 0.0 { scale } else { 0.0 });
        self.limber.set(flex);
        self.backdrop.SetIsVisible(true)?;
        self.backdrop
            .SetBrush(&c.CreateColorBrushWithColor(ui_color(p.solid))?)?;

        let mut slot = self.lens.borrow_mut();
        if let Some(l) = slot.as_mut() {
            l.params = params;
            l.wall = wall;
            l.dark = p.dark;
            l.scale = scale;
            l.last = None;
        } else {
            *slot = Lens::new(self, params, wall, scale, p.dark).ok();
        }
        drop(slot);

        // Palette tint stops already carry RGB + scaled alpha (fixed Smooth-U veil or role mask color).
        let tint = c.CreateLinearGradientBrush()?;
        tint.SetStartPoint(Vector2 { X: 0.0, Y: 0.0 })?;
        tint.SetEndPoint(Vector2 { X: 0.0, Y: 1.0 })?;
        tint.ColorStops()?
            .Append(&c.CreateColorGradientStopWithOffsetAndColor(0.0, ui_color(p.tint.0))?)?;
        tint.ColorStops()?
            .Append(&c.CreateColorGradientStopWithOffsetAndColor(1.0, ui_color(p.tint.1))?)?;
        self.tint.SetBrush(&tint)?;

        self.rim.SetIsVisible(self.lens.borrow().is_none())?;
        Ok(())
    }

    pub fn resize_overlay(&self, w: f32, h: f32) -> Result<()> {
        let s = Vector2 { X: w, Y: h };
        self.overlay_size.set((w, h));
        self.rim.SetSize(s)?;
        self.backdrop.Parent()?.SetSize(s)
    }

    pub fn tune(&self, params: Liquid) {
        if let Some(l) = self.lens.borrow_mut().as_mut() {
            l.params = params;
            l.last = None;
        }
    }

    pub fn set_apple_edge(&self, edge: AppleGlassEdgeParams) {
        if let Some(l) = self.lens.borrow_mut().as_mut() {
            if l.gpu.apple_edge != edge {
                l.gpu.apple_edge = edge;
                l.last = None;
            }
        }
    }

    pub fn update_wall(&self, wall: &Rc<Bitmap>, area: Option<(i32, i32, i32, i32)>) {
        if let Some(l) = self.lens.borrow_mut().as_mut() {
            if let Some((x, y, w, h)) = area {
                let r = self.target().rect;
                let pad = (l.params.frost * 3. + 4.) * l.scale;
                if !self.moving(Instant::now())
                    && (r.right() + pad < x as f32
                        || r.bottom() + pad < y as f32
                        || r.x - pad > (x + w) as f32
                        || r.y - pad > (y + h) as f32)
                {
                    return;
                }
            }
            l.wall = wall.clone();
            l.last = None;
        }
    }

    pub fn capture_rect(&self, now: Instant) -> Rect {
        self.lens
            .borrow()
            .as_ref()
            .map(|l| l.canvas)
            .filter(|r| r.w > 0.)
            .unwrap_or_else(|| self.shape(now).rect)
    }

    fn numbers(&self, s: Shape) -> [f32; 5] {
        let (ax, ay) = self.anchor.get();
        [
            s.rect.x + s.rect.w * ax,
            s.rect.y + s.rect.h * ay,
            s.rect.w,
            s.rect.h,
            s.radius,
        ]
    }

    pub fn set_anchor(&self, ax: f32, ay: f32) -> Result<()> {
        if self.anchor.get() == (ax, ay) {
            return Ok(());
        }
        let now = Instant::now();
        let shape = self.shape(now);
        self.anchor.set((ax, ay));
        self.props.InsertScalar(h!("ax"), ax)?;
        self.props.InsertScalar(h!("ay"), ay)?;
        self.move_to(shape, None)
    }

    fn swell(&self, by: f32) -> Result<()> {
        if self.lens.borrow().is_none() {
            return Ok(());
        }
        launch(
            &self.props,
            h!("k"),
            &mut self.thick.borrow_mut(),
            1.0,
            THICK,
            THICK.kick(by * self.limber.get().min(1.0)),
            Instant::now(),
        )
    }

    fn bend(&self, by: f32, on: Spring) -> Result<()> {
        let (now, mut flex) = (Instant::now(), self.flex.borrow_mut());
        let s = Spring::new(on.omega, if on.zeta < 1.0 { LIMBER.0 } else { LIMBER.1 });
        let push = s.kick(by * self.limber.get()) - flex.at(now).1;
        launch(&self.props, h!("f"), &mut flex, 0.0, s, push, now)
    }

    pub fn drop_at(&self, (x, y): (f32, f32)) -> Shape {
        let (r, u) = (self.target().rect, self.unit.get().max(1.0));
        let side = |all: f32| (all * DROP.0).clamp(DROP.1 * u, DROP.2 * u).min(all);
        let (w, h) = (side(r.w), side(r.h));
        let near = |at: f32, from: f32, all: f32, own: f32| {
            (at - own / 2.0).clamp(from, (from + all - own).max(from))
        };
        Shape {
            rect: Rect::new(near(x, r.x, r.w, w), near(y, r.y, r.h, h), w, h),
            radius: w.min(h) / 2.0,
        }
    }

    pub fn move_to(&self, s: Shape, spring: Option<Spring>) -> Result<()> {
        let now = Instant::now();
        let target = self.numbers(s);
        let unit = self.unit.get();
        let mut vals = self.values.borrow_mut();
        let far = [2, 3].map(|i| target[i] - vals[i].target());
        let flows = unit > 0.0 && far.iter().any(|d| d.abs() > FAR * unit);
        let Some(on) = spring.filter(|_| flows) else {
            drop(vals);
            return self.glide_to(s, spring);
        };
        let grows = far.iter().sum::<f32>() > 0.0;
        self.props.InsertVector2(
            h!("goal"),
            Vector2 {
                X: s.rect.w,
                Y: s.rect.h,
            },
        )?;
        for (i, a) in vals.iter_mut().enumerate() {
            if a.target() == target[i] && i != 4 {
                continue;
            }
            let pace = if grows { SPREADING[i] } else { GATHERING[i] };
            let pace = 1.0 + (pace - 1.0) * self.limber.get().min(1.0);
            let s = Spring::new(on.omega * pace, on.zeta);
            let bulge = if i == 4 {
                s.kick((target[2].min(target[3]) * BULGE.0).min(BULGE.1 * unit) * self.limber.get())
            } else {
                0.0
            };
            launch(&self.props, NAMES[i], a, target[i], s, bulge, now)?;
        }
        self.swell(POURED)?;
        self.bend(stretch(far, (target[2], target[3]), unit), on)
    }

    pub fn glide_to(&self, s: Shape, spring: Option<Spring>) -> Result<()> {
        let now = Instant::now();
        let target = self.numbers(s);
        if (self.values.borrow()[2].target(), self.values.borrow()[3].target())
            != (s.rect.w, s.rect.h)
        {
            self.props.InsertVector2(
                h!("goal"),
                Vector2 {
                    X: s.rect.w,
                    Y: s.rect.h,
                },
            )?;
        }
        for (i, a) in self.values.borrow_mut().iter_mut().enumerate() {
            if a.target() == target[i] && (spring.is_some() || a.settled(now)) {
                continue;
            }
            drive(&self.compositor, &self.props, NAMES[i], a, target[i], spring, now)?;
        }
        Ok(())
    }

    pub fn shape(&self, now: Instant) -> Shape {
        let v = self.values.borrow();
        let [px, py, w, h, r] = [0, 1, 2, 3, 4].map(|i| v[i].value(now));
        let (ax, ay) = self.anchor.get();
        Shape {
            rect: Rect::new(px - w * ax, py - h * ay, w, h),
            radius: r,
        }
    }

    pub fn target(&self) -> Shape {
        let v = self.values.borrow();
        let [px, py, w, h, r] = [0, 1, 2, 3, 4].map(|i| v[i].target());
        let (ax, ay) = self.anchor.get();
        Shape {
            rect: Rect::new(px - w * ax, py - h * ay, w, h),
            radius: r,
        }
    }

    pub fn settled(&self, now: Instant) -> bool {
        self.values.borrow().iter().all(|v| v.settled(now))
    }

    pub fn moving(&self, now: Instant) -> bool {
        (self.visible() || self.leaving())
            && !(self.settled(now) && self.flex.borrow().settled(now))
    }

    pub fn visible(&self) -> bool {
        self.visible.get()
    }

    pub fn leaving(&self) -> bool {
        self.fade_until.get().is_some()
    }

    pub fn show(&self) -> Result<()> {
        self.visible.set(true);
        self.fade_until.set(None);
        self.root.SetIsVisible(true)?;
        fade(&self.root, None, 1.0, Duration::ZERO, Duration::ZERO)?;
        scale(&self.root, None, 1.0, None, Duration::ZERO)
    }

    pub fn hide(&self) -> Result<()> {
        self.visible.set(false);
        self.fade_until.set(None);
        self.root.SetIsVisible(false)
    }

    pub fn press(&self, down: bool, on: Option<Spring>) -> Result<()> {
        if self.pressed.replace(down) == down {
            return Ok(());
        }
        let r = self.target().rect;
        self.root.SetCenterPoint(Vector3 {
            X: r.center_x(),
            Y: r.center_y(),
            Z: 0.0,
        })?;
        if let Some(s) = on.filter(|_| self.unit.get() > 0.0) {
            if down {
                self.swell(PRESSED)?;
            }
            self.bend(if down { SQUASH } else { -SQUASH }, s)?;
        }
        scale(&self.root, None, if down { 0.955 } else { 1.0 }, on, Duration::ZERO)
    }

    /// Verbatim Smooth-U `pop_in()`!
    pub fn pop_in(&self, from: (f32, f32), time: Duration, on: Option<Spring>) -> Result<()> {
        self.show()?;
        if time.is_zero() {
            return Ok(());
        }
        if self.unit.get() > 0.0 && on.is_some() {
            let full = self.target();
            self.move_to(self.drop_at(from), None)?;
            self.move_to(full, on)?;
            fade(&self.root, Some(0.0), 1.0, time.mul_f32(0.6), Duration::ZERO)?;
            return [&self.own.content, &self.own.above]
                .into_iter()
                .try_for_each(|v| fade(v, Some(0.0), 1.0, time * 2, time.mul_f32(0.4)));
        }
        self.root.SetCenterPoint(Vector3 {
            X: from.0,
            Y: from.1,
            Z: 0.0,
        })?;
        fade(&self.root, Some(0.0), 1.0, time, Duration::ZERO)?;
        zoom(&self.root, Some(0.93), 1.0, time)
    }

    /// Verbatim Smooth-U `pop_out()`!
    pub fn pop_out(&self, time: Duration, on: Option<Spring>) -> Result<()> {
        if time.is_zero() || !self.visible() {
            return self.hide();
        }
        self.fade_out(time)?;
        if self.unit.get() > 0.0 && on.is_some() {
            let (r, (ax, ay)) = (self.target().rect, self.anchor.get());
            return self.move_to(self.drop_at((r.x + r.w * ax, r.y + r.h * ay)), on);
        }
        zoom(&self.root, None, 0.96, time)
    }

    pub fn fade_out(&self, time: Duration) -> Result<()> {
        self.visible.set(false);
        self.fade_until.set(Some(Instant::now() + time));
        fade(&self.root, None, 0.0, time, Duration::ZERO)
    }

    fn draw_lens(&self, now: Instant) -> Option<Instant> {
        if !(self.visible() || self.leaving()) {
            return None;
        }
        let mut slot = self.lens.borrow_mut();
        let l = slot.as_mut()?;
        let moving = !self.settled(now) || !self.flex.borrow().settled(now);
        let active = moving || !self.thick.borrow().settled(now);
        let goal = self.target();
        let mut shape = if moving { self.shape(now) } else { goal };
        let next = active.then(|| now + Duration::from_millis(12));
        if shape.rect.w < 1. || shape.rect.h < 1. {
            return next;
        }

        let f = self.flex.borrow().value(now);
        let (ax, ay) = self.anchor.get();
        let r = shape.rect;
        shape.rect = Rect::new(
            r.x - r.w * ax * f,
            r.y + r.h * ay * f,
            r.w * (1. + f),
            r.h * (1. - f),
        );
        let bounds = canvas(l.canvas, shape.rect, goal.rect, moving);

        let mut params = l.params;
        params.depth = (params.depth * self.thick.borrow().value(now)).clamp(4., 60.);
        if moving {
            let speed = self
                .values
                .borrow()
                .iter()
                .map(|v| v.at(now).1.abs())
                .fold(0.0_f32, f32::max);
            let distance = self
                .numbers(shape)
                .into_iter()
                .zip(self.numbers(goal))
                .map(|(x, y)| (x - y).abs())
                .fold(0.0_f32, f32::max);
            let k = (1. - (speed * 0.018 + distance * 0.16) / (params.depth * l.scale))
                .clamp(0., 1.);
            let k = k * k * (3. - 2. * k);
            params.refraction *= k;
            params.dispersion *= k;
            params.light_intensity *= k;
            params.border *= k;
            if k == 0. {
                params.depth = 4.;
                shape = Shape {
                    rect: bounds,
                    radius: 0.,
                };
            }
        }
        let key = (shape, params, bounds);
        if l.last == Some(key) {
            return next;
        }
        let ov = self.overlay_size.get();
        let drawn = l
            .gpu
            .render(&l.wall, ov, shape, bounds, &params, l.scale, l.dark);
        if drawn.is_ok() && bounds != l.canvas {
            l.visual
                .SetSize(Vector2 {
                    X: bounds.w,
                    Y: bounds.h,
                })
                .ok()?;
            l.visual
                .SetOffset(Vector3 {
                    X: bounds.x,
                    Y: bounds.y,
                    Z: 0.,
                })
                .ok()?;
            l.canvas = bounds;
        }
        let ok = drawn.is_ok();
        let _ = l.visual.SetIsVisible(ok);
        let _ = self.backdrop.SetIsVisible(!ok);
        let _ = self.rim.SetIsVisible(!ok);
        l.last = ok.then_some(key);
        next
    }

    pub fn tick(&self, now: Instant) -> Result<Option<Instant>> {
        let mixed = self.draw_lens(now);
        match self.fade_until.get() {
            Some(t) if now >= t => self.hide().map(|_| mixed),
            other => Ok(other.into_iter().chain(mixed).min()),
        }
    }
}

pub fn drive(
    c: &Compositor,
    props: &CompositionPropertySet,
    name: &HSTRING,
    a: &mut Animated,
    target: f32,
    spring: Option<Spring>,
    now: Instant,
) -> Result<()> {
    let from = a.value(now);
    let v = a.go(now, target, spring);
    match spring {
        Some(s) if !a.settled(now) => spin(c, props, name, s, (from, v, target)),
        _ => {
            props.InsertScalar(name, target)?;
            put(props, name, target)
        }
    }
}

pub fn fade(
    v: &impl Interface,
    from: Option<f32>,
    to: f32,
    time: Duration,
    delay: Duration,
) -> Result<()> {
    let v: Visual = v.cast()?;
    if time.is_zero() {
        v.SetOpacity(to)?;
        return put(&v, h!("Opacity"), to);
    }
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    if let Some(f) = from {
        a.InsertKeyFrame(0.0, f)?;
    }
    a.InsertKeyFrameWithEasingFunction(1.0, to, &ease(&c)?)?;
    a.SetDuration(span(time))?;
    if !delay.is_zero() {
        a.SetDelayTime(span(delay))?;
        a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    }
    v.StartAnimation(h!("Opacity"), &a)
}

const SIDES: [&HSTRING; 2] = [h!("Scale.X"), h!("Scale.Y")];

pub fn zoom(v: &impl Interface, from: Option<f32>, to: f32, time: Duration) -> Result<()> {
    let v: Visual = v.cast()?;
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    if let Some(f) = from {
        a.InsertKeyFrame(0.0, f)?;
    }
    a.InsertKeyFrameWithEasingFunction(1.0, to, &ease(&c)?)?;
    a.SetDuration(span(time.max(Duration::from_millis(1))))?;
    SIDES.iter().try_for_each(|n| v.StartAnimation(n, &a))
}

pub fn put(o: &impl Interface, name: &HSTRING, v: f32) -> Result<()> {
    let o: CompositionObject = o.cast()?;
    let a = o.Compositor()?.CreateScalarKeyFrameAnimation()?;
    a.InsertKeyFrame(0.0, v)?;
    a.InsertKeyFrame(1.0, v)?;
    a.SetDuration(span(Duration::from_millis(1)))?;
    o.StartAnimation(name, &a)
}

pub fn go(
    o: &impl Interface,
    name: &HSTRING,
    from: Option<f32>,
    to: f32,
    on: Option<Spring>,
    after: Duration,
) -> Result<()> {
    let o: CompositionObject = o.cast()?;
    let c = o.Compositor()?;
    let Some(s) = on.filter(|_| from != Some(to)) else {
        return put(&o, name, to);
    };
    let a = c.CreateSpringScalarAnimation()?;
    a.SetDampingRatio(s.zeta)?;
    a.SetPeriod(span(s.period()))?;
    a.SetFinalValue(&single(to)?)?;
    if let Some(f) = from {
        a.SetInitialValue(&single(f)?)?;
    }
    if !after.is_zero() {
        a.SetDelayTime(span(after))?;
        a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    }
    o.StartAnimation(name, &a)
}

pub fn scale(
    v: &impl Interface,
    from: Option<f32>,
    to: f32,
    on: Option<Spring>,
    after: Duration,
) -> Result<()> {
    SIDES.iter().try_for_each(|n| go(v, n, from, to, on, after))
}

pub fn ease(c: &Compositor) -> Result<CubicBezierEasingFunction> {
    c.CreateCubicBezierEasingFunction(Vector2 { X: 0.16, Y: 1.0 }, Vector2 { X: 0.3, Y: 1.0 })
}
