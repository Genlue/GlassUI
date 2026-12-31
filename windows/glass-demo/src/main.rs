//! GlassUI Demo —— 纯 `glass-view` 声明式展示应用。
//!
//! 运行：`cargo run -p glass-demo`
//! 截图：`cargo run -p glass-demo -- --page components --shot %TEMP%\components.png`
//! 应用级参数：`--page overview|components|materials|settings`（也接受 `0..3`）、
//! `--overlay sheet|alert|actionsheet|popover|menu`、`--filter <关键词>`、`--expand`。
//! 宿主级参数：`--shot <png>`、`--dark`、`--size WxH`、`--click x,y`、`--type`、`--key`、`--wheel`
//! （由 `glass_view::host` 处理，见 `docs/GLASSUI_DECLARATIVE.md` §1 / §3.7）。
//!
//! 结构：`data.rs`（纯逻辑 / 单测）→ `app.rs`（State 集合 + `App`）→ `pages/`（四页 Element 树）。
//! 整个 `src` 里没有任何手算布局、绘制或命中代码。

mod app;
mod data;
mod pages;

fn main() {
    glass_view::host::launch::<app::DemoApp>(glass_view::host::AppOptions { title: "GlassUI Demo".into(), width: 1280.0, height: 820.0, min_width: 1040.0, min_height: 680.0, ..Default::default() });
}
