//! Regression guard for the per-frame render walk: node payloads (element kind, props and
//! child index lists) must be borrowed from the retained arena, not cloned on every visit.

const RENDER: &str = include_str!("../src/render.rs");
const LAYOUT_PASS: &str = include_str!("../src/runtime/layout_pass.rs");

#[test]
fn render_walk_and_visual_pass_do_not_clone_arena_payloads() {
    for needle in [
        "node.el.kind.clone()",
        "node.el.props.clone()",
        "node.children.clone()",
        "for c in children",
        "for &c in &children",
    ] {
        assert!(
            !RENDER.contains(needle),
            "render.rs must not contain `{needle}` (borrow the arena node instead)"
        );
    }
    assert!(
        !LAYOUT_PASS.contains("node.children.clone()"),
        "compute_arena_visuals must borrow `node.children` instead of cloning it"
    );
}
