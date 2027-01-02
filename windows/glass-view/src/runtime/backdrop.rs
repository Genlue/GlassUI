//! App-declared window backdrop (`App::backdrop`).
//!
//! The runtime evaluates `App::backdrop` once per rebuild (inside the state tracker and
//! with its own hook namespace), flattens the returned element tree into a private node
//! arena, lays it out at the full viewport and caches it here. `render_frame` paints that
//! arena raw into the page layer — below the docked sidebar and below every glass surface.
//! Without a backdrop the page layer stays the plain solid `theme.window_bg(dark)`.

use super::*;
use glass_core::ColorF;

/// Laid-out backdrop arena (independent of the main tree: never hit-tested, focused,
/// animated or exposed to UIA).
pub(crate) struct BackdropArena {
    pub nodes: Vec<Node>,
    pub states: HashMap<u32, NodeState>,
}

/// One raw primitive of the active window backdrop, in paint order (see
/// [`Runtime::backdrop_primitives`]). GPU-free introspection for tests / tooling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BackdropPrimitive {
    /// Laid-out rect in dp, after `.offset` / `.scale` (the painted `visual` rect).
    pub rect: Rect,
    /// Element kind name: `"zstack"` / `"vstack"` / `"hstack"` / `"scroll_view"` /
    /// `"group"` / `"spacer"` / `"rectangle"` / `"text"` / `"icon"` / `"divider"` /
    /// `"badge"`. Glass controls and runtime widgets are skipped at paint time and are not
    /// reported here.
    pub kind: &'static str,
    /// Resolved fill colour: a `rectangle`'s `.fg(..)` fill, or the `.background(..)`
    /// colour of any node (`None` = no fill).
    pub fill: Option<ColorF>,
}

fn primitive_kind(kind: &ElementKind) -> Option<&'static str> {
    Some(match kind {
        ElementKind::Stack(StackDir::Z) => "zstack",
        ElementKind::Stack(StackDir::V) => "vstack",
        ElementKind::Stack(StackDir::H) => "hstack",
        ElementKind::Grid { .. } => "grid",
        ElementKind::Wrap => "wrap",
        ElementKind::CustomLayout(_) => "custom_layout",
        ElementKind::ListRow { .. } => "list_row",
        ElementKind::Scroll => "scroll_view",
        ElementKind::Group => "group",
        ElementKind::Spacer => "spacer",
        ElementKind::Text(_) => "text",
        ElementKind::Icon(_) => "icon",
        ElementKind::Shape(_) => "rectangle",
        ElementKind::Divider(_) => "divider",
        ElementKind::Badge(_) => "badge",
        ElementKind::Image(_) => "image",
        ElementKind::AmbientMesh(_) => "ambient_mesh",
        // Everything else (panel / card / button / fields / widgets / window_shell) is a
        // glass node and is ignored by the backdrop painter.
        _ => return None,
    })
}

impl Runtime {
    /// Evaluates `App::backdrop` and caches its laid-out arena (`None` when the app does
    /// not declare a backdrop). Called from `rebuild` with the runtime's state tracker
    /// installed, so `State` reads inside `backdrop()` subscribe exactly like `body()`.
    pub(super) fn rebuild_backdrop(&mut self) -> Vec<crate::state::SignalRead> {
        let mut hooks = std::mem::take(&mut self.backdrop_hooks);
        let waker = self.waker.clone();
        let shared = self.shared.clone();
        let viewport = self.viewport;
        let (element, snaps) = {
            let app = &mut self.app;
            let mut cx = Cx {
                hooks: &mut hooks,
                index: 0,
                viewport,
                shared: &shared,
            };
            crate::state::observe_read_snapshots(|| track(waker, || app.backdrop(&mut cx)))
        };
        self.backdrop_hooks = hooks;
        let Some(root) = element else {
            if self.backdrop.take().is_some() {
                self.backdrop_gen = self.backdrop_gen.wrapping_add(1);
            }
            return snaps;
        };
        // Sequential ids in a private arena: backdrop nodes never collide with main-tree
        // node ids (separate `states` map) and never enter `path_ids` / `keys` / focus.
        let mut next_id = 1u32;
        let (nodes, _overlays) = flatten_tree(root, &mut |_, _| {
            let id = next_id;
            next_id += 1;
            id
        });
        if nodes.is_empty() {
            if self.backdrop.take().is_some() {
                self.backdrop_gen = self.backdrop_gen.wrapping_add(1);
            }
            return snaps;
        }
        let out = crate::layout::compute(
            &nodes,
            nodes.len(),
            &[],
            viewport,
            &*self.measure,
            &HashMap::new(),
            &HashMap::new(),
            None,
            &self.environment,
        );
        let mut states: HashMap<u32, NodeState> = HashMap::with_capacity(nodes.len());
        for (i, node) in nodes.iter().enumerate() {
            // `first_build = true`: a backdrop is static per rebuild — `.opacity` /
            // `.offset` / `.scale` apply at their target values (no enter transition, no
            // spring), which is exactly what `NodeState::new` initialises the springs to.
            let mut st = NodeState::new(node, true);
            st.rect = out.rects[i];
            st.clip = out.clips[i];
            states.insert(node.id, st);
        }
        super::layout_pass::compute_arena_visuals(&nodes, &mut states, Some(0), &self.environment);
        self.backdrop = Some(BackdropArena { nodes, states });
        self.backdrop_gen = self.backdrop_gen.wrapping_add(1);
        snaps
    }

    /// Whether the app currently declares a window backdrop (`App::backdrop` returned
    /// `Some`). `false` → the page layer is the plain solid `theme.window_bg(dark)`.
    pub fn backdrop_active(&self) -> bool {
        self.backdrop
            .as_ref()
            .map_or(false, |b| !b.nodes.is_empty())
    }

    /// Laid-out raw primitives of the active backdrop in paint order (empty when the app
    /// declares none): exactly the nodes the page-layer painter visits, so glass controls
    /// and their subtrees are absent, and fully transparent nodes (`.opacity(0)`) are
    /// omitted. Text metrics come from the runtime's text measurer.
    pub fn backdrop_primitives(&self) -> Vec<BackdropPrimitive> {
        let Some(bd) = &self.backdrop else {
            return Vec::new();
        };
        let mut out = Vec::new();
        collect_primitives(&bd.nodes, &bd.states, 0, &mut out);
        out
    }
}

/// Pre-order walk mirroring the painter (`render.rs::paint_backdrop_node`): containers
/// recurse, raw leaves are reported, glass nodes are skipped together with their subtree.
fn collect_primitives(
    nodes: &[Node],
    states: &HashMap<u32, NodeState>,
    idx: usize,
    out: &mut Vec<BackdropPrimitive>,
) {
    let node = &nodes[idx];
    let Some(st) = states.get(&node.id) else {
        return;
    };
    if st.eff_opacity <= 0.003 {
        return;
    }
    let Some(kind) = primitive_kind(&node.el.kind) else {
        return;
    };
    let bg_fill = node.el.props.background.as_ref().map(|b| b.color);
    let fill = match &node.el.kind {
        ElementKind::Shape(spec) => spec.fill.or(bg_fill),
        _ => bg_fill,
    };
    out.push(BackdropPrimitive {
        rect: st.visual,
        kind,
        fill,
    });
    if matches!(
        node.el.kind,
        ElementKind::Stack(_)
            | ElementKind::Grid { .. }
            | ElementKind::Wrap
            | ElementKind::CustomLayout(_)
            | ElementKind::ListRow { .. }
            | ElementKind::Group
            | ElementKind::Scroll
    ) {
        for &c in &node.children {
            collect_primitives(nodes, states, c, out);
        }
    }
}
