//! GlassUI Starter —— 官方 `glass-view` 声明式应用模板。
//!
//! 运行：`cargo run -p glass-starter`
//! 截图：`cargo run -p glass-starter -- --shot ..\starter.png`
//! 应用级参数：`--page 0|1|blank`、`--blank`、`--sheet`、`--details`、`--confirm`（在 `app.rs` 里用 `cx.args()` 读取）。
//! 宿主级参数：`--shot <png>`、`--dark`、`--size WxH`、`--click x,y`、`--type`、`--key`、`--wheel`、`--drag`（由 `glass_view::host` 处理）。
//!
//! 结构：`model.rs`（纯逻辑 / 可单测）→ `app.rs`（State + `App::body`）→ `pages.rs`（页面 Element 树）。
//! 完整指南见 `docs/GLASSUI_DECLARATIVE.md`。

mod app;
mod model;
mod pages;

fn main() {
    glass_view::host::launch::<app::StarterApp>(glass_view::host::AppOptions {
        title: "GlassUI Starter".into(),
        width: 1080.0,
        height: 720.0,
        min_width: 900.0,
        min_height: 600.0,
        ..Default::default()
    });
}
