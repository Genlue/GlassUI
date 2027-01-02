//! Stage 4 Presentation System & Unified Semantics/Accessibility integration tests
//! (Charter Chapters 8.5 & 12).

use glass_view::prelude::*;
use glass_view::runtime::Runtime;
use glass_view::FakeTextMeasure;

struct SemanticsApp {
    enabled: State<bool>,
    volume: State<f32>,
}

impl App for SemanticsApp {
    fn new(cx: &mut AppCx) -> Self {
        Self {
            enabled: cx.use_state(|| true),
            volume: cx.use_state(|| 0.65f32),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![
            button("Play")
                .key("play-btn")
                .accessibility_label("Play Track")
                .accessibility_hint("Starts audio playback")
                .accessibility_action("Queue Next"),
            toggle(self.enabled.binding())
                .key("power-toggle")
                .accessibility_label("Spatial Audio"),
            slider(self.volume.binding())
                .key("vol-slider")
                .accessibility_label("Master Volume")
                .accessibility_value("65%"),
            vstack(vec![
                text("Now Playing").key("np-title"),
                text("Nocturne Op. 9").key("np-track"),
            ])
            .key("merged-card")
            .accessibility_role(SemanticRole::Group)
            .accessibility_merge_descendants(true),
            vstack(vec![button("Hidden Action").key("hidden-child")])
                .key("hidden-group")
                .accessibility_hidden(true),
        ])
    }
}

#[test]
fn semantic_tree_exposes_roles_states_actions_merge_and_hidden_rules() {
    let mut rt = Runtime::new::<SemanticsApp>((600.0, 480.0));
    rt.set_measure(Box::new(FakeTextMeasure::default()));
    rt.sync();

    let tree = rt.semantic_tree();

    let play = tree.find_by_key("play-btn").expect("play-btn semantic node");
    assert_eq!(play.role, SemanticRole::Button);
    assert_eq!(play.label, "Play Track");
    assert_eq!(play.hint.as_deref(), Some("Starts audio playback"));
    assert!(play.actions.contains(&SemanticAction::Activate));
    assert!(play.actions.contains(&SemanticAction::Focus));
    assert!(play.actions.contains(&SemanticAction::Custom("Queue Next".into())));

    let sw = tree.find_by_key("power-toggle").expect("power-toggle");
    assert_eq!(sw.role, SemanticRole::Switch);
    assert_eq!(sw.state.checked, Some(true));

    let vol = tree.find_by_key("vol-slider").expect("vol-slider");
    assert_eq!(vol.role, SemanticRole::Slider);
    assert_eq!(vol.value.as_deref(), Some("65%"));
    assert!(vol.actions.contains(&SemanticAction::Increment));
    assert!(vol.actions.contains(&SemanticAction::Decrement));

    // Merged card combines descendant labels and does not emit separate child semantic nodes.
    let card = tree.find_by_key("merged-card").expect("merged-card");
    assert!(card.label.contains("Now Playing") && card.label.contains("Nocturne Op. 9"));
    assert!(card.children.is_empty());
    assert!(tree.find_by_key("np-title").is_none());
    assert!(tree.find_by_key("np-track").is_none());

    // Hidden group and its descendants are omitted from both semantic_tree and UIA bridge.
    assert!(tree.find_by_key("hidden-group").is_none());
    assert!(tree.find_by_key("hidden-child").is_none());

    let uia = glass_view::uia::from_semantic_tree(&tree, (0.0, 0.0), 1.0);
    assert!(uia.iter().any(|n| n.name == "Play Track"));
    assert!(!uia.iter().any(|n| n.name == "Hidden Action"));
}

struct PresentationApp {
    sheet_open: State<bool>,
}

impl App for PresentationApp {
    fn new(cx: &mut AppCx) -> Self {
        Self {
            sheet_open: cx.use_state(|| false),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let open = self.sheet_open.get();
        let sheet_open = self.sheet_open.clone();
        let close_flag = self.sheet_open.clone();
        vstack(vec![
            button("Open Sheet")
                .key("open-btn")
                .on_click(move || sheet_open.set(true))
                .sheet(
                    open,
                    move || close_flag.set(false),
                    || {
                        vstack(vec![
                            text("Modal Sheet Title").key("sheet-title"),
                            button("Confirm").key("sheet-confirm"),
                        ])
                        .width(300.0)
                        .height(180.0)
                    },
                ),
            button("Background Action").key("bg-btn"),
        ])
    }
}

#[test]
fn presentation_tracks_modal_focus_trap_and_restores_focus_on_dismiss() {
    let mut rt = Runtime::new::<PresentationApp>((640.0, 480.0));
    rt.set_measure(Box::new(FakeTextMeasure::default()));
    rt.sync();

    // Focus the opening button before presenting the modal sheet.
    rt.focus_next(false);
    let open_id = rt.id_of_key("open-btn").expect("open-btn id");
    assert_eq!(rt.focused(), Some(open_id));
    assert!(rt.top_modal_presentation().is_none());

    // Open the sheet by activating the focused button (Space).
    rt.key_down(0x20, false, false);
    rt.sync();

    let modal = rt.top_modal_presentation().expect("modal sheet presentation");
    assert_eq!(modal.kind, PresentationKind::Sheet);
    assert!(modal.modal);
    assert!(modal.traps_focus);
    assert!(modal.dismiss_on_escape);
    assert_eq!(modal.anchor_key.as_deref(), Some("open-btn"));
    assert_eq!(modal.saved_focus_id, Some(open_id));

    // Semantic tree marks nodes inside the sheet as modal.
    let tree = rt.semantic_tree();
    let confirm = tree.find_by_key("sheet-confirm").expect("sheet-confirm semantic node");
    assert!(confirm.state.modal);

    // Tab traversal is trapped inside the sheet (bg-btn is not reachable).
    let tab = rt.tab_order();
    assert_eq!(tab, vec![rt.id_of_key("sheet-confirm").unwrap()]);

    // Dismiss via unified presentation API and verify focus restores to open-btn.
    assert!(rt.dismiss_top_presentation());
    rt.sync();
    assert!(rt.top_modal_presentation().is_none());
    assert_eq!(rt.focused(), Some(open_id));
}

#[test]
fn uia_from_semantic_tree_preserves_hierarchy_modal_and_window_origin() {
    struct ModalHost {
        open: State<bool>,
    }
    impl App for ModalHost {
        fn new(cx: &mut AppCx) -> Self {
            Self {
                open: cx.use_state(|| true),
            }
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            let open = self.open.clone();
            vstack(vec![button("Trigger")
                .key("trigger")
                .accessibility_hint("Opens modal sheet")
                .sheet(self.open.get(), move || open.set(false), || {
                    vstack(vec![button("Save")
                        .key("modal-save")
                        .accessibility_value("ready")])
                    .accessibility_role(SemanticRole::Group)
                    .accessibility_label("Modal Form")
                })])
        }
    }

    let mut rt = Runtime::new::<ModalHost>((640.0, 480.0));
    rt.set_window_origin_px(120.0, 80.0);
    rt.settle_animations();

    // GeometrySnapshot uses the real synced window origin in Screen coordinate space.
    let snap = rt.geometry_of_key("trigger").expect("trigger geometry");
    assert_eq!(snap.window_origin_px, (120.0, 80.0));
    let win_r = snap.frame_in(CoordinateSpace::Window);
    let scr_r = snap.frame_in(CoordinateSpace::Screen);
    assert!((scr_r.x - (120.0 + win_r.x * snap.dpi_scale)).abs() < 1e-3);
    assert!((scr_r.y - (80.0 + win_r.y * snap.dpi_scale)).abs() < 1e-3);

    // SemanticTree -> UIA snapshot exposes modal sheet nodes, help text, value, and parent/child links.
    let sem = rt.semantic_tree();
    let uia_nodes = glass_view::uia::from_semantic_tree(&sem, (120.0, 80.0), 1.0);
    let save_idx = uia_nodes
        .iter()
        .position(|n| n.name == "Save")
        .expect("modal Save button must be exposed to UIA");
    assert!(uia_nodes[save_idx].is_modal);
    assert_eq!(uia_nodes[save_idx].value.as_deref(), Some("ready"));
    let trigger = uia_nodes
        .iter()
        .find(|n| n.name == "Trigger")
        .expect("Trigger button in UIA");
    assert_eq!(trigger.help_text.as_deref(), Some("Opens modal sheet"));
    assert!(uia_nodes.iter().any(|n| !n.children.is_empty()));
}

#[test]
fn uia_actions_invoke_toggle_and_set_value_on_runtime() {
    struct ActionApp {
        clicks: State<u32>,
        enabled: State<bool>,
        draft: State<String>,
    }
    impl App for ActionApp {
        fn new(cx: &mut AppCx) -> Self {
            Self {
                clicks: cx.use_state(|| 0u32),
                enabled: cx.use_state(|| false),
                draft: cx.use_state(String::new),
            }
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            let clicks = self.clicks.clone();
            vstack(vec![
                button("Run")
                    .key("act-btn")
                    .on_click(move || clicks.update(|c| *c += 1)),
                toggle(self.enabled.clone()).key("act-toggle"),
                text_field(self.draft.clone()).key("act-input"),
                text(format!(
                    "{}:{}:{}",
                    self.clicks.get(),
                    self.enabled.get(),
                    self.draft.get()
                ))
                .key("act-summary"),
            ])
        }
    }

    let mut rt = Runtime::new::<ActionApp>((400.0, 300.0));
    rt.sync();

    let btn_id = rt.id_of_key("act-btn").unwrap();
    let tog_id = rt.id_of_key("act-toggle").unwrap();
    let inp_id = rt.id_of_key("act-input").unwrap();

    assert!(rt.apply_uia_action(glass_view::uia::UiaAction::Invoke(btn_id)));
    assert!(rt.apply_uia_action(glass_view::uia::UiaAction::Toggle(tog_id)));
    assert!(rt.apply_uia_action(glass_view::uia::UiaAction::SetValue(
        inp_id,
        "hello-uia".to_string()
    )));
    rt.sync();

    let sem = rt.semantic_tree();
    let summary = sem.find_by_key("act-summary").expect("summary node");
    assert_eq!(summary.label, "1:true:hello-uia");
}

#[test]
fn uia_actions_invoke_toggle_set_value_and_focus() {
    struct ActionApp {
        clicks: State<u32>,
        checked: State<bool>,
        draft: State<String>,
    }
    impl App for ActionApp {
        fn new(cx: &mut AppCx) -> Self {
            Self {
                clicks: cx.use_state(|| 0u32),
                checked: cx.use_state(|| false),
                draft: cx.use_state(|| "init".to_string()),
            }
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            let c = self.clicks.clone();
            vstack(vec![
                button(format!("Count {}", self.clicks.get()))
                    .key("act-btn")
                    .on_click(move || c.set(c.get() + 1)),
                toggle(self.checked.clone()).key("act-toggle"),
                text_field(self.draft.clone()).key("act-input"),
            ])
        }
    }

    let mut rt = Runtime::new::<ActionApp>((400.0, 300.0));
    rt.sync();

    let btn_id = rt.id_of_key("act-btn").unwrap();
    let tog_id = rt.id_of_key("act-toggle").unwrap();
    let inp_id = rt.id_of_key("act-input").unwrap();

    // Verify UIA snapshot exposes pattern capabilities.
    let sem = rt.semantic_tree();
    let uia_nodes = glass_view::uia::from_semantic_tree(&sem, (0.0, 0.0), 1.0);
    assert!(uia_nodes.iter().find(|n| n.node_id == btn_id).unwrap().can_invoke);
    assert_eq!(
        uia_nodes.iter().find(|n| n.node_id == tog_id).unwrap().toggle_state,
        Some(false)
    );

    // Execute UIA actions on the UI thread via Runtime::apply_uia_action.
    assert!(rt.apply_uia_action(glass_view::uia::UiaAction::Focus(inp_id)));
    assert_eq!(rt.focused(), Some(inp_id));
    assert!(rt.apply_uia_action(glass_view::uia::UiaAction::Invoke(btn_id)));
    assert!(rt.apply_uia_action(glass_view::uia::UiaAction::Toggle(tog_id)));
    assert!(rt.apply_uia_action(glass_view::uia::UiaAction::SetValue(
        inp_id,
        "updated".to_string(),
    )));
    rt.sync();

    let sem2 = rt.semantic_tree();
    assert_eq!(sem2.find_by_key("act-btn").unwrap().label, "Count 1");
    assert_eq!(sem2.find_by_key("act-toggle").unwrap().state.checked, Some(true));
    assert_eq!(sem2.find_by_key("act-input").unwrap().value.as_deref(), Some("updated"));
}

#[test]
fn uia_range_value_slider_and_presentation_outside_click_metadata() {
    assert!(PresentationKind::Sheet.dismiss_on_outside_click());
    assert!(PresentationKind::ActionSheet.dismiss_on_outside_click());

    struct SliderApp {
        val: State<f32>,
    }
    impl App for SliderApp {
        fn new(cx: &mut AppCx) -> Self {
            Self {
                val: cx.use_state(|| 0.25f32),
            }
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            vstack(vec![
                slider(self.val.clone()).key("vol-slider"),
                text(format!("{:.2}", self.val.get()))
                    .key("vol-readout")
                    .standard_material(glass_core::StandardMaterial::Regular, 8.0),
            ])
            .reduce_motion(true)
        }
    }

    let mut rt = Runtime::new::<SliderApp>((400.0, 240.0));
    rt.sync();

    let sid = rt.id_of_key("vol-slider").unwrap();
    let sem = rt.semantic_tree();
    let snode = sem.find_by_key("vol-slider").unwrap();
    assert_eq!(snode.range_value, Some((0.25, 0.0, 1.0)));

    let uia_nodes = glass_view::uia::from_semantic_tree(&sem, (0.0, 0.0), 1.0);
    assert_eq!(
        uia_nodes.iter().find(|n| n.node_id == sid).unwrap().range_value,
        Some((0.25, 0.0, 1.0))
    );

    assert!(rt.apply_uia_action(glass_view::uia::UiaAction::SetRangeValue(sid, 0.75)));
    rt.sync();
    let sem2 = rt.semantic_tree();
    assert_eq!(sem2.find_by_key("vol-readout").unwrap().label, "0.75");
}
