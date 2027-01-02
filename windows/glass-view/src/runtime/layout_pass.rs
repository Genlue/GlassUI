//! `Runtime` layout_pass methods (split out of `runtime/mod.rs`; behavior unchanged).

use super::*;

impl Runtime {
    pub(super) fn run_layout(&mut self) {
        let mut scrolls: HashMap<u32, f32> = HashMap::new();
        let mut hscrolls: HashMap<u32, f32> = HashMap::new();
        for node in &self.nodes {
            if matches!(node.el.kind, ElementKind::Scroll) {
                if let Some(st) = self.states.get(&node.id) {
                    if st.scroll.value.abs() > 1e-6 {
                        scrolls.insert(node.id, st.scroll.value);
                    }
                    if st.scroll_x.value.abs() > 1e-6 {
                        hscrolls.insert(node.id, st.scroll_x.value);
                    }
                }
            }
        }
        let out = crate::layout::compute(
            &self.nodes,
            self.main_len,
            &self.overlays,
            self.viewport,
            &*self.measure,
            &scrolls,
            &hscrolls,
            self.shell_split_for_layout(),
            &self.environment,
        );
        self.overlay_rects = out.overlay_rects.clone();
        for i in 0..self.nodes.len() {
            let rect = out.rects[i];
            let clip = out.clips[i];
            let scroll_max = out.scroll_max[i];
            let hscroll_max = out.hscroll_max[i];
            if let Some(st) = self.states.get_mut(&self.nodes[i].id) {
                st.rect = rect;
                st.clip = clip;
                st.scroll_max = scroll_max;
                if let Some(req_y) = self.nodes[i].el.props.scroll_to {
                    let changed = st
                        .scroll_to_req
                        .map(|prev| (prev - req_y).abs() > 0.5)
                        .unwrap_or(true);
                    if changed {
                        st.scroll_to_req = Some(req_y);
                        st.scroll.target = req_y.clamp(0.0, scroll_max);
                    }
                } else {
                    st.scroll_to_req = None;
                }
                st.scroll.target = st.scroll.target.clamp(0.0, scroll_max);
                if st.scroll.value > scroll_max {
                    st.scroll.value = scroll_max;
                }
                st.scroll_x_max = hscroll_max;
                st.scroll_x.target = st.scroll_x.target.clamp(0.0, hscroll_max);
                if st.scroll_x.value > hscroll_max {
                    st.scroll_x.value = hscroll_max;
                }
            }
        }
        self.layout = out;
        self.layout_dirty = false;
        // Window shell: selection pill target + scroll clamp follow the new layout.
        self.sync_shell_targets();
        self.relayout_ghosts();
    }

    /// Re-derives each exiting ghost's slot from the fresh layout so it follows reflow (e.g.
    /// rows inserted / removed above it, the viewport resized). The ghost root is placed
    /// where it would sit among its (new) parent's children at its old child index: after
    /// the previous sibling + spacing for `VStack` / `Scroll` (below it) and `HStack` (right
    /// of it). The whole ghost arena is translated by the delta; inner arrangement and size
    /// stay as removed. Ghosts never participate in hit-testing / focus / events.
    pub(super) fn relayout_ghosts(&mut self) {
        if self.ghosts.is_empty() {
            return;
        }
        for g in &mut self.ghosts {
            let Some(root_id) = g.nodes.first().map(|n| n.id) else {
                continue;
            };
            let Some(root_cur) = g.states.get(&root_id).map(|s| s.rect) else {
                continue;
            };
            let Some(parent_path) = g.parent_path.as_ref() else {
                continue;
            };
            let Some(&pid) = self.path_ids.get(parent_path) else {
                continue;
            };
            let Some(pidx) = self.nodes.iter().position(|n| n.id == pid) else {
                continue;
            };
            let parent = &self.nodes[pidx];
            let Some(p_rect) = self.states.get(&pid).map(|s| s.rect) else {
                continue;
            };
            let padding = parent.el.props.padding;
            let spacing = parent
                .el
                .props
                .spacing
                .unwrap_or(match parent.el.kind {
                    ElementKind::Stack(StackDir::V)
                    | ElementKind::Stack(StackDir::H)
                    | ElementKind::Scroll => 8.0,
                    _ => 0.0,
                });
            let content_x = p_rect.x + padding;
            let content_y = p_rect.y + padding;
            // Slot anchor: the nearest preceding old sibling that still exists in the new
            // tree; without any, the ghost starts at the parent's content origin.
            let prev = g.prev_paths.iter().rev().find_map(|path| {
                let &id = self.path_ids.get(path)?;
                self.states.get(&id).map(|s| s.rect)
            });
            let (nx, ny) = match parent.el.kind {
                ElementKind::Stack(StackDir::V) | ElementKind::Scroll => (
                    content_x,
                    match prev {
                        Some(r) => r.bottom() + spacing,
                        None => content_y,
                    },
                ),
                ElementKind::Stack(StackDir::H) => (
                    match prev {
                        Some(r) => r.right() + spacing,
                        None => content_x,
                    },
                    content_y,
                ),
                _ => continue,
            };
            let (dx, dy) = (nx - root_cur.x, ny - root_cur.y);
            if dx.abs() > 1e-4 || dy.abs() > 1e-4 {
                for st in g.states.values_mut() {
                    st.rect.x += dx;
                    st.rect.y += dy;
                    if let Some(c) = st.clip.as_mut() {
                        c.x += dx;
                        c.y += dy;
                    }
                }
            }
        }
    }

    pub(super) fn compute_visuals(&mut self) {
        if self.nodes.is_empty() {
            return;
        }
        // One pass per arena segment: the main tree (root 0) and every overlay subtree. An
        // overlay root starts with fresh offset / opacity / enabled state, so overlay
        // content is never shifted or faded by its anchor's ancestors.
        compute_arena_visuals(&self.nodes, &mut self.states, Some(0), &self.environment);
        for ov in &self.overlays {
            if let Some(root) = ov.root {
                compute_arena_visuals(&self.nodes, &mut self.states, Some(root), &self.environment);
            }
        }
        // Exiting ghosts animate their own snapshot arena.
        for g in &mut self.ghosts {
            compute_arena_visuals(&g.nodes, &mut g.states, Some(0), &self.environment);
        }
        // Publish live `(scroll_offset_y, viewport_height)` for keyed `scroll_view`s so
        // `virtual_scroll_list` / `virtual_scroll_grid` automatically re-slice on scroll.
        let mut metrics = self.shared.scroll_metrics.borrow_mut();
        let vkeys = self.shared.virtual_scroll_keys.borrow();
        let vwindows = self.shared.virtual_scroll_windows.borrow();
        let mut virtual_moved = false;
        for node in &self.nodes {
            if !matches!(node.el.kind, ElementKind::Scroll) {
                continue;
            }
            let Some(ref key) = node.el.key else {
                continue;
            };
            let Some(st) = self.states.get(&node.id) else {
                continue;
            };
            let cur = (st.scroll.value, st.visual.h.max(1.0));
            let prev = metrics.insert(key.clone(), cur);
            if vkeys.contains(key) {
                if let Some(meta) = vwindows.get(key) {
                    let next = crate::geometry::VirtualWindow::compute(
                        meta.row_count,
                        meta.row_height,
                        meta.spacing,
                        cur.0,
                        cur.1,
                        meta.overscan,
                    );
                    if (next.start, next.end) != meta.last_range {
                        virtual_moved = true;
                    }
                } else if let Some((old_off, old_h)) = prev {
                    if (old_off - cur.0).abs() > 0.5 || (old_h - cur.1).abs() > 0.5 {
                        virtual_moved = true;
                    }
                } else if cur.0.abs() > 0.5 || (cur.1 - self.viewport.1).abs() > 0.5 {
                    virtual_moved = true;
                }
            }
        }
        drop(vwindows);
        drop(vkeys);
        drop(metrics);
        if virtual_moved {
            self.dirty.set(true);
        }
    }

    /// Contiguous arena range `[root, hi)` covered by the subtree rooted at `root`.
    pub(super) fn subtree_range(&self, root: usize) -> (usize, usize) {
        let mut hi = (root + 1).min(self.nodes.len());
        let mut stack = vec![root];
        while let Some(i) = stack.pop() {
            for &c in &self.nodes[i].children {
                hi = hi.max(c + 1);
                stack.push(c);
            }
        }
        (root, hi)
    }

    /// Queries the multi-coordinate-space [`crate::geometry::GeometrySnapshot`] for a keyed node.
    pub fn geometry_of_key(&self, key: &str) -> Option<crate::geometry::GeometrySnapshot> {
        let id = *self.keys.get(key)?.first()?;
        let idx = self.nodes.iter().position(|n| n.id == id)?;
        let st = self.states.get(&id)?;
        let parent_rect = self.nodes[idx]
            .parent
            .and_then(|pidx| self.nodes.get(pidx))
            .and_then(|pnode| self.states.get(&pnode.id))
            .map(|pst| pst.rect)
            .unwrap_or_else(|| Rect::new(0.0, 0.0, self.viewport.0, self.viewport.1));
        Some(crate::geometry::GeometrySnapshot {
            window_rect: st.visual,
            parent_rect,
            visible_clip: st.clip,
            dpi_scale: self.input.dpi_scale.max(0.01),
            window_origin_px: self.window_origin_px,
        })
    }
}

/// Computes `visual` rects, effective opacity / enabled flags and animated clips for the
/// subtree rooted at `root` inside one arena (`nodes` + `states`). Shared by the live arena
/// (main tree and overlay subtrees) and by exiting ghosts (their own snapshot arena).
pub(super) fn compute_arena_visuals(
    nodes: &[Node],
    states: &mut HashMap<u32, NodeState>,
    root: Option<usize>,
    root_env: &crate::environment::Environment,
) {
    let Some(root) = root else {
        return;
    };
    if root >= nodes.len() {
        return;
    }
    compute_node_visuals(nodes, states, root, 0.0, 0.0, 1.0, true, 1.0, root_env);
}

#[allow(clippy::too_many_arguments)]
fn compute_node_visuals(
    nodes: &[Node],
    states: &mut HashMap<u32, NodeState>,
    idx: usize,
    pdx: f32,
    pdy: f32,
    pop: f32,
    pen: bool,
    ptop: f32,
    env: &crate::environment::Environment,
) {
    let node = &nodes[idx];
    let enabled = node.el.props.enabled;
    let id = node.id;
    let children = &node.children;
    // Zero-allocation fast path: borrow ancestor `Environment` directly unless this node
    // explicitly declares an `.environment(..)` modifier.
    let owned_env: crate::environment::Environment;
    let eff_env = if let Some(ref modifier) = node.el.props.environment {
        let mut next = env.clone();
        modifier(&mut next);
        owned_env = next;
        &owned_env
    } else {
        env
    };
    let eff_rm = eff_env.reduce_motion;
    let Some(st) = states.get_mut(&id) else {
        return;
    };
    if eff_rm {
        st.anim.opacity.snap(st.anim.opacity.target);
        st.anim.off_x.snap(st.anim.off_x.target);
        st.anim.off_y.snap(st.anim.off_y.target);
        st.anim.scale.snap(st.anim.scale.target);
    }
    let dx = pdx + st.anim.off_x.value;
    let dy = pdy + st.anim.off_y.value;
    let sc = st.anim.scale.value.max(0.001);
    let r = st.rect;
    let cx = r.x + r.w * 0.5;
    let cy = r.y + r.h * 0.5;
    let vw = r.w * sc;
    let vh = r.h * sc;
    let visual = Rect::new(cx - vw * 0.5 + dx, cy - vh * 0.5 + dy, vw, vh);
    let op = (pop * st.anim.opacity.value.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    // Target visibility ignores in-flight transition / animation values.
    let top = (ptop * st.anim.opacity.target.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    let en = pen && enabled;
    st.visual = visual;
    st.eff_opacity = op;
    st.eff_target_opacity = top;
    st.eff_enabled = en;
    st.eff_reduce_motion = eff_rm;
    st.vclip = st.clip.map(|c| Rect::new(c.x + dx, c.y + dy, c.w, c.h));
    for &c in children {
        compute_node_visuals(nodes, states, c, dx, dy, op, en, top, eff_env);
    }
}
