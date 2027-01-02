//! Stage 2 Runtime Maturation tests:
//! - Subtree-scoped `Environment` inheritance & isolation
//! - `on_appear`, `on_disappear`, and identity-bound `.task(..)` auto-cancellation
//! - `Transaction` / `without_animation` and completion callbacks
//! - `observe_reads` dependency tracking

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use glass_core::{ColorF, ContrastPreference};
use glass_view::prelude::*;
use glass_view::Runtime;

#[test]
fn environment_inherits_down_subtree_without_polluting_siblings() {
    #[derive(Clone, PartialEq, Debug)]
    struct AppService(&'static str);

    struct EnvApp;
    impl App for EnvApp {
        fn new(_cx: &mut AppCx) -> Self {
            Self
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            let green = ColorF::from_hex(0x36D167);
            vstack(vec![
                vstack(vec![text("Inside").key("inside")])
                    .dark(true)
                    .environment_tint(green)
                    .reduce_motion(true)
                    .environment(|env| {
                        env.color.contrast = ContrastPreference::Increased;
                        env.set_dependency(Rc::new(AppService("scoped")));
                    }),
                text("Sibling").key("sibling"),
            ])
        }
    }

    let mut rt = Runtime::new::<EnvApp>((640.0, 480.0));
    rt.sync();

    let inside = rt.effective_environment_of_key("inside").expect("inside env");
    assert!(inside.color.is_dark());
    assert_eq!(inside.color.tint_override, Some(ColorF::from_hex(0x36D167)));
    assert!(inside.reduce_motion);
    assert_eq!(inside.color.contrast, ContrastPreference::Increased);
    assert_eq!(
        inside.dependency::<AppService>().as_deref(),
        Some(&AppService("scoped"))
    );

    let sibling = rt
        .effective_environment_of_key("sibling")
        .expect("sibling env");
    assert!(!sibling.color.is_dark());
    assert_eq!(sibling.color.tint_override, None);
    assert!(!sibling.reduce_motion);
    assert_eq!(sibling.color.contrast, ContrastPreference::Standard);
    assert_eq!(sibling.dependency::<AppService>(), None);
}

#[test]
fn lifecycle_on_appear_on_disappear_and_task_cancel_follow_stable_identity() {
    let log: Rc<RefCell<Vec<&'static str>>> = Rc::new(RefCell::new(Vec::new()));
    let show = State::new(true);
    let item_key = State::new("k1");
    let tick_counter = State::new(0u32);
    let cancelled_count = Rc::new(Cell::new(0u32));

    struct LifeApp {
        show: State<bool>,
        item_key: State<&'static str>,
        tick_counter: State<u32>,
        log: Rc<RefCell<Vec<&'static str>>>,
        cancelled_count: Rc<Cell<u32>>,
    }

    impl App for LifeApp {
        fn new(_cx: &mut AppCx) -> Self {
            unreachable!()
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            let show = self.show.get();
            let k = self.item_key.get();
            let _n = self.tick_counter.get();
            let log_a = self.log.clone();
            let log_d = self.log.clone();
            let cc = self.cancelled_count.clone();
            vstack(vec![optional(show.then(move || {
                text("Item")
                    .key(k)
                    .on_appear(move || log_a.borrow_mut().push("appear"))
                    .on_disappear(move || log_d.borrow_mut().push("disappear"))
                    .task(move |token| {
                        let cc = cc.clone();
                        token.on_cancel(move || cc.set(cc.get() + 1));
                    })
            }))])
        }
    }

    // Use Runtime::mount with custom app via a small wrapper using thread-local init.
    thread_local! {
        static INIT_APP: RefCell<Option<LifeApp>> = const { RefCell::new(None) };
    }
    struct Holder(LifeApp);
    impl App for Holder {
        fn new(_cx: &mut AppCx) -> Self {
            Self(INIT_APP.with(|c| c.borrow_mut().take().unwrap()))
        }
        fn body(&mut self, cx: &mut Cx) -> Element {
            self.0.body(cx)
        }
    }

    INIT_APP.with(|c| {
        *c.borrow_mut() = Some(LifeApp {
            show: show.clone(),
            item_key: item_key.clone(),
            tick_counter: tick_counter.clone(),
            log: log.clone(),
            cancelled_count: cancelled_count.clone(),
        });
    });

    let mut rt = Runtime::new::<Holder>((400.0, 300.0));
    rt.sync();
    assert_eq!(*log.borrow(), vec!["appear"]);
    assert_eq!(rt.active_task_node_count(), 1);
    assert_eq!(cancelled_count.get(), 0);

    // Benign update with same key: must NOT re-fire appear or cancel task.
    tick_counter.set(1);
    rt.sync();
    assert_eq!(*log.borrow(), vec!["appear"]);
    assert_eq!(rt.active_task_node_count(), 1);
    assert_eq!(cancelled_count.get(), 0);

    // Identity change ("k1" -> "k2"): must cancel old task, fire disappear, then appear + spawn new task.
    item_key.set("k2");
    rt.sync();
    assert_eq!(*log.borrow(), vec!["appear", "disappear", "appear"]);
    assert_eq!(rt.active_task_node_count(), 1);
    assert_eq!(cancelled_count.get(), 1);

    // Unmount completely: must cancel active task and fire disappear.
    show.set(false);
    rt.sync();
    assert_eq!(
        *log.borrow(),
        vec!["appear", "disappear", "appear", "disappear"]
    );
    assert_eq!(rt.active_task_node_count(), 0);
    assert_eq!(cancelled_count.get(), 2);
}

#[test]
fn transaction_without_animation_snaps_and_fires_completion() {
    let flag = State::new(false);
    let completed = Rc::new(Cell::new(false));

    thread_local! {
        static FLAG_SLOT: RefCell<Option<State<bool>>> = const { RefCell::new(None) };
    }
    struct TxApp(State<bool>);
    impl App for TxApp {
        fn new(_cx: &mut AppCx) -> Self {
            Self(FLAG_SLOT.with(|s| s.borrow_mut().take().unwrap()))
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            let on = self.0.get();
            text("Animated")
                .key("anim")
                .opacity(if on { 1.0 } else { 0.2 })
                .animation(SpringSpec::smooth(0.28))
        }
    }

    FLAG_SLOT.with(|s| *s.borrow_mut() = Some(flag.clone()));
    let mut rt = Runtime::new::<TxApp>((320.0, 200.0));
    rt.sync();
    assert!((rt.opacity_of_key("anim").unwrap() - 0.2).abs() < 1e-3);

    let done = completed.clone();
    rt.with_transaction(
        Transaction::new()
            .without_animation()
            .on_complete(move || done.set(true)),
        |_rt| {
            flag.set(true);
        },
    );
    rt.sync();

    assert!((rt.opacity_of_key("anim").unwrap() - 1.0).abs() < 1e-3);
    assert!(completed.get());
}

#[test]
fn observe_reads_tracks_only_states_actually_read() {
    let a = State::new(10i32);
    let b = State::new(20i32);
    let c = State::new(30i32);

    let (sum, reads) = observe_reads(|| a.get() + c.get());
    assert_eq!(sum, 40);
    assert!(reads.contains(&a.id()));
    assert!(reads.contains(&c.id()));
    assert!(!reads.contains(&b.id()));
}

#[test]
fn global_reduce_motion_snaps_without_transaction() {
    struct MotionApp {
        visible: State<bool>,
    }
    impl App for MotionApp {
        fn new(cx: &mut AppCx) -> Self {
            Self {
                visible: cx.use_state(|| false),
            }
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            let op = if self.visible.get() { 1.0 } else { 0.0 };
            let v = self.visible.clone();
            vstack(vec![
                button("Toggle")
                    .key("toggle-motion")
                    .on_click(move || v.set(true)),
                text("Fade")
                    .key("fade-node")
                    .opacity(op)
                    .animation(SpringSpec::smooth(0.35)),
            ])
        }
    }

    let mut rt = Runtime::new::<MotionApp>((400.0, 200.0));
    let mut env = rt.environment().clone();
    env.reduce_motion = true;
    rt.set_environment(env);
    rt.sync();
    rt.settle_animations();

    // Trigger state mutation via click WITHOUT any explicit Transaction — global reduce_motion must snap.
    let r = rt.rect_of_key("toggle-motion").expect("toggle-motion rect");
    rt.pointer_down(r.x + 10.0, r.y + 10.0);
    rt.pointer_up(r.x + 10.0, r.y + 10.0);
    rt.sync();
    assert!((rt.opacity_of_key("fade-node").unwrap() - 1.0).abs() < 1e-3);
}

#[test]
fn cx_with_scope_isolates_custom_component_state_across_conditionals() {
    struct ScopedCounterApp {
        show_first: State<bool>,
    }
    impl App for ScopedCounterApp {
        fn new(cx: &mut AppCx) -> Self {
            Self {
                show_first: cx.use_state(|| true),
            }
        }
        fn body(&mut self, cx: &mut Cx) -> Element {
            let show_first = self.show_first.get();
            let toggle = self.show_first.clone();
            let mut rows = vec![button("Toggle")
                .key("toggle-first")
                .on_click(move || toggle.update(|v| *v = !*v))];
            if show_first {
                rows.push(cx.with_scope("counter-a", |scx| {
                    let count = scx.use_state(|| 10u32);
                    let c = count.clone();
                    button(format!("A:{}", count.get()))
                        .key("btn-a")
                        .on_click(move || c.update(|v| *v += 1))
                }));
            }
            rows.push(cx.with_scope("counter-b", |scx| {
                let count = scx.use_state(|| 20u32);
                let c = count.clone();
                button(format!("B:{}", count.get()))
                    .key("btn-b")
                    .on_click(move || c.update(|v| *v += 1))
            }));
            vstack(rows)
        }
    }

    let mut rt = Runtime::new::<ScopedCounterApp>((400.0, 240.0));
    rt.sync();
    // Bump counter-b from 20 -> 21.
    let rb = rt.rect_of_key("btn-b").expect("btn-b rect");
    rt.pointer_down(rb.x + 10.0, rb.y + 10.0);
    rt.pointer_up(rb.x + 10.0, rb.y + 10.0);
    rt.sync();
    assert_eq!(rt.semantic_tree().find_by_key("btn-b").unwrap().label, "B:21");

    // Hide counter-a; counter-b MUST keep its own scoped state (21) instead of colliding with counter-a!
    let rtgl = rt.rect_of_key("toggle-first").expect("toggle-first rect");
    rt.pointer_down(rtgl.x + 10.0, rtgl.y + 10.0);
    rt.pointer_up(rtgl.x + 10.0, rtgl.y + 10.0);
    rt.sync();
    assert!(rt.semantic_tree().find_by_key("btn-a").is_none());
    assert_eq!(rt.semantic_tree().find_by_key("btn-b").unwrap().label, "B:21");
}

#[test]
fn runtime_mount_instance_accepts_preconstructed_app_and_continuous_fx_does_not_starve_completion() {
    let flag = State::new(false);
    let completed = Rc::new(Cell::new(false));
    struct FxApp(State<bool>);
    impl App for FxApp {
        fn new(_cx: &mut AppCx) -> Self {
            unreachable!()
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            let on = self.0.get();
            vstack(vec![
                ambient_mesh([ColorF::from_hex(0x3482FF); 4]),
                text("Item").key("fx-item").opacity(if on { 1.0 } else { 0.3 }),
            ])
        }
    }
    let mut rt = Runtime::mount_instance(
        FxApp(flag.clone()),
        glass_view::runtime::RuntimeOptions {
            viewport: (400.0, 240.0),
            ..Default::default()
        },
    );
    rt.sync();

    let done = completed.clone();
    rt.with_transaction(
        Transaction::new()
            .with_animation(SpringSpec::snappy(0.1))
            .on_complete(move || done.set(true)),
        |_rt| flag.set(true),
    );
    rt.sync();
    for _ in 0..60 {
        rt.tick(0.016);
    }
    assert!(
        completed.get(),
        "continuous ambient_mesh must not starve Transaction::on_complete"
    );
}

#[test]
fn set_theme_toggles_reduce_transparency_both_ways() {
    let mut rt = Runtime::mount_instance(
        struct_app_noop(),
        glass_view::runtime::RuntimeOptions {
            viewport: (320.0, 200.0),
            ..Default::default()
        },
    );
    let mut t = rt.theme().clone();
    t.reduce_transparency = true;
    rt.set_theme(t.clone());
    assert_eq!(
        rt.environment().color.transparency,
        glass_core::TransparencyPreference::Reduced
    );
    t.reduce_transparency = false;
    rt.set_theme(t);
    assert_eq!(
        rt.environment().color.transparency,
        glass_core::TransparencyPreference::Normal
    );
}

fn struct_app_noop() -> impl App {
    struct Noop;
    impl App for Noop {
        fn new(_cx: &mut AppCx) -> Self {
            Self
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            text("ok")
        }
    }
    Noop
}

#[test]
fn observe_reads_skips_rebuild_when_no_read_signal_changed() {
    let read_state = State::new(1i32);
    let unread_state = State::new(100i32);
    let builds = Rc::new(Cell::new(0u32));

    struct DepApp {
        read_state: State<i32>,
        builds: Rc<Cell<u32>>,
    }
    impl App for DepApp {
        fn new(_cx: &mut AppCx) -> Self {
            unreachable!()
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            self.builds.set(self.builds.get() + 1);
            text(format!("val={}", self.read_state.get()))
        }
    }

    let mut rt = Runtime::mount_instance(
        DepApp {
            read_state: read_state.clone(),
            builds: builds.clone(),
        },
        glass_view::runtime::RuntimeOptions {
            viewport: (320.0, 120.0),
            ..Default::default()
        },
    );
    rt.sync();
    assert_eq!(builds.get(), 1);
    assert!(rt.last_read_signals().contains(&read_state.id()));
    assert!(!rt.last_read_signals().contains(&unread_state.id()));

    // Spurious dirty signal (unread state mutated, none of the read signals changed version)
    // should skip re-running App::body.
    unread_state.set(200);
    rt.tick(0.016);
    rt.sync();
    assert_eq!(builds.get(), 1);

    // Triggering dirty directly via host wake without mutating any read signal also skips.
    rt.toast("ping");
    rt.sync();
    assert_eq!(builds.get(), 1);

    // Mutating the actually-read signal MUST rebuild.
    read_state.set(2);
    rt.sync();
    assert_eq!(builds.get(), 2);
}

#[test]
fn transaction_queues_are_isolated_per_runtime_instance() {
    let mut rt_a = Runtime::mount_instance(
        struct_app_noop(),
        glass_view::runtime::RuntimeOptions {
            viewport: (200.0, 120.0),
            ..Default::default()
        },
    );
    let mut rt_b = Runtime::mount_instance(
        struct_app_noop(),
        glass_view::runtime::RuntimeOptions {
            viewport: (200.0, 120.0),
            ..Default::default()
        },
    );
    rt_a.sync();
    rt_b.sync();

    let done_a = Rc::new(Cell::new(false));
    let done_a_c = done_a.clone();
    rt_a.with_transaction(
        Transaction::new()
            .without_animation()
            .on_complete(move || done_a_c.set(true)),
        |_rt| {},
    );
    assert_eq!(rt_a.pending_transaction_count(), 1);
    assert_eq!(rt_b.pending_transaction_count(), 0);

    // Syncing/rebuilding rt_b must NOT drain or fire rt_a's transaction.
    rt_b.mark_dirty();
    rt_b.sync();
    assert_eq!(rt_a.pending_transaction_count(), 1);
    assert!(!done_a.get());

    // Rebuilding rt_a drains and executes only rt_a's transaction.
    rt_a.mark_dirty();
    rt_a.sync();
    assert_eq!(rt_a.pending_transaction_count(), 0);
    assert!(done_a.get());
}

#[test]
fn measure_node_respects_subtree_dynamic_type_scale() {
    struct ScaledApp;
    impl App for ScaledApp {
        fn new(_cx: &mut AppCx) -> Self {
            Self
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            vstack(vec![
                text("Hello").font_size(14.0).key("normal-text"),
                vstack(vec![text("Hello").font_size(14.0).key("scaled-text")])
                    .environment(|env| env.color.dynamic_type_scale = 1.5),
            ])
        }
    }

    let mut rt = Runtime::new::<ScaledApp>((400.0, 300.0));
    rt.sync();
    let r_norm = rt.rect_of_key("normal-text").expect("normal rect");
    let r_scaled = rt.rect_of_key("scaled-text").expect("scaled rect");
    assert!(
        r_scaled.h > r_norm.h * 1.25,
        "expected scaled text height ({}) > normal ({}) * 1.25",
        r_scaled.h,
        r_norm.h
    );
}

#[test]
fn presentation_stack_updates_immediately_on_toast() {
    let mut rt = Runtime::mount_instance(
        struct_app_noop(),
        glass_view::runtime::RuntimeOptions {
            viewport: (360.0, 240.0),
            ..Default::default()
        },
    );
    rt.sync();
    assert!(rt.presentations().is_empty());
    rt.toast("saved");
    let pres = rt.presentations();
    assert_eq!(pres.len(), 1);
    assert_eq!(pres[0].kind, PresentationKind::Toast);
}
