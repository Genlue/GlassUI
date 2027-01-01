//! Integration tests for the app-declared window backdrop (`App::backdrop`): default solid
//! background, explicit declarative raw backdrop laid out at the full viewport, State
//! subscriptions inside `backdrop()`, hook namespace isolation and glass-node skipping.
//! No GPU needed (the backdrop is pure layout + raw-paint metadata).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use glass_view::prelude::*;
use glass_view::{Rect};
use glass_view::runtime::Runtime;

mod common;
use common::{approx, fake};

// ============================================================ 1. default = solid colour

struct PlainApp {
    count: State<i32>,
}

impl App for PlainApp {
    fn new(cx: &mut AppCx) -> Self {
        Self {
            count: cx.use_state(|| 0),
        }
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![text(format!("n={}", self.count.get())).key("n")]).padding(10.0)
    }
}

#[test]
fn default_app_has_no_backdrop_solid_page_only() {
    let mut rt = Runtime::new::<PlainApp>((320.0, 200.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    assert!(!rt.backdrop_active(), "a default App must not declare a backdrop");
    assert!(rt.backdrop_primitives().is_empty());
    // The main tree is unaffected.
    assert!(rt.rect_of_key("n").is_some());
}

// ============================================================ 2. explicit declarative backdrop

struct StageApp {
    page: State<usize>,
    builds: State<i32>,
    body_runs: Rc<Cell<u32>>,
    backdrop_runs: Rc<Cell<u32>>,
}

type StageHandles = (State<usize>, State<i32>, Rc<Cell<u32>>, Rc<Cell<u32>>);
thread_local! {
    static STAGE: RefCell<Option<StageHandles>> = const { RefCell::new(None) };
}

const BLUE: ColorF = ColorF::rgba(0.23, 0.48, 0.98, 0.30);
const PURPLE: ColorF = ColorF::rgba(0.50, 0.36, 0.95, 0.26);

impl App for StageApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            page: cx.use_state(|| 0usize),
            builds: cx.use_state(|| 0i32),
            body_runs: Rc::new(Cell::new(0)),
            backdrop_runs: Rc::new(Cell::new(0)),
        };
        STAGE.with(|s| {
            *s.borrow_mut() = Some((
                app.page.clone(),
                app.builds.clone(),
                app.body_runs.clone(),
                app.backdrop_runs.clone(),
            ))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        self.body_runs.set(self.body_runs.get() + 1);
        vstack(vec![text(format!("p{}", self.page.get())).key("page")]).padding(10.0)
    }

    fn backdrop(&mut self, cx: &mut Cx) -> Option<Element> {
        self.backdrop_runs.set(self.backdrop_runs.get() + 1);
        if self.page.get() != 1 {
            return None;
        }
        let (vw, vh) = cx.viewport();
        Some(
            zstack(vec![
                rectangle()
                    .frame(vw * 0.5, vh * 0.5)
                    .radius(40.0)
                    .fg(BLUE)
                    .offset(vw * 0.25, -vh * 0.25)
                    .key("blue"),
                rectangle().frame(120.0, 80.0).fg(PURPLE).key("violet"),
            ])
            .key("stage"),
        )
    }
}

fn stage_handles() -> StageHandles {
    STAGE.with(|s| s.borrow().clone().expect("app mounted"))
}

#[test]
fn backdrop_none_by_default_and_some_when_declared() {
    let mut rt = Runtime::new::<StageApp>((400.0, 300.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    assert!(!rt.backdrop_active());
    assert!(rt.backdrop_primitives().is_empty());

    let (page, _builds, body_runs, backdrop_runs) = stage_handles();
    assert_eq!(body_runs.get(), 1);
    assert_eq!(backdrop_runs.get(), 1, "backdrop is evaluated during rebuild");

    page.set(1);
    rt.sync();
    assert!(rt.backdrop_active(), "backdrop declared on page 1");
    assert_eq!(body_runs.get(), 2, "body rebuilds alongside the backdrop");
    assert_eq!(backdrop_runs.get(), 2, "backdrop re-evaluated on the same rebuild");

    // Back to a page without a backdrop → solid background again.
    page.set(0);
    rt.sync();
    assert!(!rt.backdrop_active());
    assert!(rt.backdrop_primitives().is_empty());
}

#[test]
fn backdrop_is_laid_out_at_full_viewport_with_fill_colors_and_offsets() {
    let mut rt = Runtime::new::<StageApp>((400.0, 300.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (page, _b, _br, _bdr) = stage_handles();
    page.set(1);
    rt.sync();

    let prims = rt.backdrop_primitives();
    assert_eq!(prims.len(), 3, "zstack + 2 rectangles: {prims:?}");
    // Root zstack fills the whole viewport.
    assert_eq!(prims[0].kind, "zstack");
    assert_eq!(prims[0].rect, Rect::new(0.0, 0.0, 400.0, 300.0));
    assert_eq!(prims[0].fill, None);
    // First rectangle: centred in the viewport (0.5*400 x 0.5*300) then offset by
    // (+0.25*400, -0.25*300) → centre (300, 75) → rect (200, 0, 200, 150); fill = .fg(BLUE).
    assert_eq!(prims[1].kind, "rectangle");
    assert!(approx(prims[1].rect.x, 200.0), "{:?}", prims[1].rect);
    assert!(approx(prims[1].rect.y, 0.0), "{:?}", prims[1].rect);
    assert!(approx(prims[1].rect.w, 200.0), "{:?}", prims[1].rect);
    assert!(approx(prims[1].rect.h, 150.0), "{:?}", prims[1].rect);
    assert_eq!(prims[1].fill, Some(BLUE));
    // Second rectangle: centred, 120x80, violet fill.
    assert_eq!(prims[2].kind, "rectangle");
    assert_eq!(prims[2].rect, Rect::new(140.0, 110.0, 120.0, 80.0));
    assert_eq!(prims[2].fill, Some(PURPLE));

    // The rest of the tree (body) is untouched: the keyed body text still exists, and no
    // backdrop key leaks into the main tree's key lookup.
    assert!(rt.rect_of_key("page").is_some());
    assert!(rt.id_of_key("stage").is_none(), "backdrop nodes never enter the main tree");
    assert!(rt.id_of_key("blue").is_none());
}

// ============================================================ 3. State subscriptions

#[test]
fn state_read_only_in_backdrop_still_marks_runtime_dirty() {
    struct BackdropOnlyState {
        tint: State<ColorF>,
        body_runs: Rc<Cell<u32>>,
    }
    thread_local! {
        static ONLY: RefCell<Option<(State<ColorF>, Rc<Cell<u32>>)>> = const { RefCell::new(None) };
    }
    impl App for BackdropOnlyState {
        fn new(cx: &mut AppCx) -> Self {
            let tint = cx.use_state(|| ColorF::rgba(1.0, 0.0, 0.0, 1.0));
            let body_runs = Rc::new(Cell::new(0));
            ONLY.with(|o| *o.borrow_mut() = Some((tint.clone(), body_runs.clone())));
            Self { tint, body_runs }
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            self.body_runs.set(self.body_runs.get() + 1);
            vstack(vec![text("static").key("static")]).padding(10.0)
        }
        fn backdrop(&mut self, _cx: &mut Cx) -> Option<Element> {
            // Only `backdrop()` reads `tint` (and `body` never touches it).
            Some(zstack(vec![rectangle().fill().fg(self.tint.get())]))
        }
    }

    let mut rt = Runtime::new::<BackdropOnlyState>((200.0, 120.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (tint, body_runs) = ONLY.with(|o| o.borrow().clone().unwrap());
    assert!(rt.backdrop_active());
    let before = rt.backdrop_primitives();
    assert_eq!(before[1].fill, Some(ColorF::rgba(1.0, 0.0, 0.0, 1.0)));
    assert_eq!(rt.backdrop_primitives()[1].rect, Rect::new(0.0, 0.0, 200.0, 120.0));
    assert_eq!(body_runs.get(), 1);
    // Clean sync: no rebuild, no re-evaluation.
    rt.sync();
    assert_eq!(body_runs.get(), 1);
    assert!(!rt.is_dirty());

    // A write to a State only read inside `backdrop()` marks the runtime dirty and the next
    // sync re-runs `body` (normal dirty semantics) and the backdrop with the new colour.
    tint.set(ColorF::rgba(0.0, 0.0, 1.0, 1.0));
    assert!(rt.is_dirty(), "State read in backdrop() subscribes like body()");
    rt.sync();
    assert_eq!(body_runs.get(), 2);
    assert_eq!(rt.backdrop_primitives()[1].fill, Some(ColorF::rgba(0.0, 0.0, 1.0, 1.0)));
}

#[test]
fn dark_appearance_is_visible_to_backdrop_through_cx_dark() {
    struct DarkApp {
        runs: Rc<Cell<u32>>,
    }
    impl App for DarkApp {
        fn new(_cx: &mut AppCx) -> Self {
            Self { runs: Rc::new(Cell::new(0)) }
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            vstack(vec![text("x")]).padding(10.0)
        }
        fn backdrop(&mut self, cx: &mut Cx) -> Option<Element> {
            self.runs.set(self.runs.get() + 1);
            // Light / dark palettes chosen by the app from `cx.dark()`.
            let fill = if cx.dark() {
                ColorF::rgba(0.0, 0.0, 0.0, 0.5)
            } else {
                ColorF::rgba(1.0, 1.0, 1.0, 0.5)
            };
            Some(zstack(vec![rectangle().fill().fg(fill)]))
        }
    }

    let mut rt = Runtime::new::<DarkApp>((160.0, 100.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    assert_eq!(rt.backdrop_primitives()[1].fill, Some(ColorF::rgba(1.0, 1.0, 1.0, 0.5)));
    rt.set_dark(true);
    rt.sync();
    assert_eq!(rt.backdrop_primitives()[1].fill, Some(ColorF::rgba(0.0, 0.0, 0.0, 0.5)));
}

// ============================================================ 4. hook namespace + skipping

#[test]
fn backdrop_use_state_has_its_own_hook_namespace() {
    struct HookApp {
        body_state: State<f32>,
    }
    thread_local! {
        static HOOKS: RefCell<Option<State<f32>>> = const { RefCell::new(None) };
    }
    impl App for HookApp {
        fn new(cx: &mut AppCx) -> Self {
            Self {
                body_state: cx.use_state(|| 7.5_f32),
            }
        }
        fn body(&mut self, cx: &mut Cx) -> Element {
            // First `body` hook slot: a different type/value than the backdrop hook.
            let local: State<i32> = cx.use_state(|| -3);
            vstack(vec![text(format!("{} {}", self.body_state.get(), local.get()))]).padding(10.0)
        }
        fn backdrop(&mut self, cx: &mut Cx) -> Option<Element> {
            // Slot 0 of the backdrop namespace — must NOT collide with `body`'s slot 0.
            let alpha: State<f32> = cx.use_state(|| 0.25);
            HOOKS.with(|h| *h.borrow_mut() = Some(alpha.clone()));
            Some(zstack(vec![rectangle().fill().fg(ColorF::rgba(0.2, 0.4, 0.9, alpha.get()))]))
        }
    }

    let mut rt = Runtime::new::<HookApp>((180.0, 90.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    rt.sync();
    assert_eq!(
        rt.backdrop_primitives()[1].fill,
        Some(ColorF::rgba(0.2, 0.4, 0.9, 0.25)),
        "backdrop hook state keeps its own value across rebuilds"
    );
    // The body hook state is intact too (its text still renders from both states).
    let alpha = HOOKS.with(|h| h.borrow().clone().unwrap());
    alpha.set(0.75);
    rt.sync();
    assert_eq!(rt.backdrop_primitives()[1].fill, Some(ColorF::rgba(0.2, 0.4, 0.9, 0.75)));
}

#[test]
fn glass_nodes_inside_backdrop_are_ignored_and_raw_kinds_are_reported() {
    struct MixedApp;
    impl App for MixedApp {
        fn new(_cx: &mut AppCx) -> Self {
            Self
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            vstack(vec![text("x")]).padding(10.0)
        }
        fn backdrop(&mut self, _cx: &mut Cx) -> Option<Element> {
            Some(
                zstack(vec![
                    glass_panel(vstack(vec![button("ignored"), text_field(State::new(String::new()))])).key("glass"),
                    rectangle().fill().fg(ColorF::rgba(0.9, 0.5, 0.3, 0.4)).key("raw"),
                    divider().width(100.0).height(2.0),
                ])
                .padding(0.0),
            )
        }
    }

    let mut rt = Runtime::new::<MixedApp>((240.0, 160.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    assert!(rt.backdrop_active());
    let prims = rt.backdrop_primitives();
    // zstack, rectangle, divider — the panel (and its glass children) is skipped.
    let kinds: Vec<&str> = prims.iter().map(|p| p.kind).collect();
    assert_eq!(kinds, vec!["zstack", "rectangle", "divider"]);
    assert_eq!(prims[1].rect, Rect::new(0.0, 0.0, 240.0, 160.0));
    assert_eq!(prims[1].fill, Some(ColorF::rgba(0.9, 0.5, 0.3, 0.4)));
    assert_eq!(prims[2].rect, Rect::new(70.0, 79.0, 100.0, 2.0));
    // Glass nodes never enter the main tree either.
    assert!(rt.id_of_key("glass").is_none());
    assert!(rt.id_of_key("raw").is_none());
}

#[test]
fn backdrop_follows_viewport_resize() {
    let mut rt = Runtime::new::<StageApp>((400.0, 300.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (page, _b, _br, _bdr) = stage_handles();
    page.set(1);
    rt.sync();
    assert_eq!(rt.backdrop_primitives()[0].rect, Rect::new(0.0, 0.0, 400.0, 300.0));

    // A resize marks the runtime dirty (host calls `sync`), which re-runs `body` + `backdrop`,
    // so a backdrop sized from `cx.viewport()` follows the new window size.
    rt.set_viewport(640.0, 480.0);
    rt.mark_dirty();
    rt.sync();
    assert_eq!(rt.backdrop_primitives()[0].rect, Rect::new(0.0, 0.0, 640.0, 480.0));
}
