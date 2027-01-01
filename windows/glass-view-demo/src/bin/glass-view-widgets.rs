//! Widgets showcase for the declarative runtime: the SwiftUI-27-parity leaf controls added
//! on top of `glass-view` — `picker` (menu dropdown), `checkbox`, `radio_group`, `stepper`,
//! `progress` / `progress_ring`, `gauge`, the chart family (`bar_chart`, `area_chart`,
//! `donut_chart`, `sparkline`) and `disclosure`.
//!
//! Every control is declarative: the runtime owns layout, hit-testing, hover / press,
//! keyboard routing, the picker popup and the two-way bindings; `glass_ui` leaf components
//! do the drawing.
//!
//! CLI (same host flags as `glass-view-demo`):
//!   cargo run -p glass-view-demo --bin glass-view-widgets -- --shot %TEMP%\glass-view-widgets.png
//!   cargo run -p glass-view-demo --bin glass-view-widgets -- --dark --shot %TEMP%\glass-view-widgets-dark.png
//!   cargo run -p glass-view-demo --bin glass-view-widgets -- --preset alt --shot %TEMP%\glass-view-widgets-alt.png
//!   (picker popup open: add `--click <x,y on the trigger>` before `--shot`; see the
//!    keyed rects printed with GLASS_VIEW_DUMP=1)
//!
//! Presets: `default` (map style 标准地图, disclosure open), `alt` (卫星地图 at the zoom
//! max, disclosure collapsed, alternate progress / gauge / chart data).

use glass_view::host::{launch, AppOptions};
use glass_view::prelude::*;

const GREEN: ColorF = ColorF::from_hex(0x22C55E);
const AMBER: ColorF = ColorF::from_hex(0xF59E0B);
const MUTED: ColorF = ColorF::rgba(0.42, 0.45, 0.52, 0.95);

const MAP_STYLES: [&str; 3] = ["标准地图", "混合地图", "卫星地图"];
const ROUTE_PREFS: [&str; 3] = ["最快路线", "避开收费", "风景优先"];
const QUALITIES: [&str; 3] = ["高", "中", "低"];

struct WidgetsApp {
    map_style: State<usize>,
    traffic: State<bool>,
    offline: State<bool>,
    route: State<usize>,
    zoom: State<f32>,
    duration: State<f32>,
    advanced: State<bool>,
    perspective: State<bool>,
    quality: State<usize>,
    download: State<f32>,
    upload: State<f32>,
    charge: State<f32>,
    data_flow: State<f32>,
}

impl App for WidgetsApp {
    fn new(cx: &mut AppCx) -> Self {
        let alt = cx.arg_value("--preset") == Some("alt");
        Self {
            map_style: cx.use_state(|| if alt { 2usize } else { 0usize }),
            traffic: cx.use_state(|| !alt),
            offline: cx.use_state(|| false),
            route: cx.use_state(|| if alt { 1usize } else { 0usize }),
            zoom: cx.use_state(|| if alt { 20.0f32 } else { 12.0f32 }),
            duration: cx.use_state(|| if alt { 7.5f32 } else { 2.5f32 }),
            advanced: cx.use_state(|| !alt),
            perspective: cx.use_state(|| true),
            quality: cx.use_state(|| if alt { 2usize } else { 0usize }),
            download: cx.use_state(|| if alt { 0.22f32 } else { 0.68f32 }),
            upload: cx.use_state(|| if alt { 0.86f32 } else { 0.42f32 }),
            charge: cx.use_state(|| if alt { 0.24f32 } else { 0.72f32 }),
            data_flow: cx.use_state(|| if alt { 0.88f32 } else { 0.36f32 }),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let download = self.download.get();
        let upload = self.upload.get();
        let charge = self.charge.get();
        let data_flow = self.data_flow.get();

        let header = hstack(vec![
            vstack(vec![
                text("声明式控件集").font_size(26.0).font_weight(FontWeight::Bold),
                text("Picker · Checkbox · RadioGroup · Stepper · Progress · Gauge · Charts · Disclosure —— 运行时拥有布局 / 命中 / 焦点 / 绑定，glass-ui 叶子组件负责绘制")
                    .font_size(14.0)
                    .fg(MUTED)
                    .wrap(true),
            ])
            .spacing(3.0)
            .align(Align::Start)
            .flex(1.0),
            badge("SwiftUI 27 对齐"),
        ])
        .align(Align::Center)
        .spacing(12.0);

        // ------------------------------------------------------------ left: form controls
        let left = card(
            vstack(vec![
                text("表单控件").font_size(20.0).font_weight(FontWeight::SemiBold),
                text("点击 Picker 打开选项弹层（选中行 ✓ / 点击外部或 Esc 关闭）；Checkbox 整行可点；Stepper 到边界自动禁用一侧。")
                    .font_size(13.0)
                    .fg(MUTED)
                    .wrap(true),
                text("地图样式").font_size(13.0).font_weight(FontWeight::Medium).fg(MUTED),
                picker(self.map_style.clone(), &MAP_STYLES).key("map-picker"),
                checkbox(self.traffic.clone(), "显示实时路况").key("traffic"),
                checkbox(self.offline.clone(), "离线模式（禁用示例）")
                    .key("offline")
                    .enabled(false),
                text("路线偏好").font_size(13.0).font_weight(FontWeight::Medium).fg(MUTED),
                radio_group(self.route.clone(), &ROUTE_PREFS).key("route"),
                divider(),
                stepper(self.zoom.clone(), 0.0..=20.0, 1.0)
                    .key("zoom-stepper")
                    .label("缩放")
                    .width(308.0),
                stepper(self.duration.clone(), 0.0..=10.0, 0.5)
                    .key("duration-stepper")
                    .width(308.0),
                divider(),
                disclosure("高级设置", self.advanced.clone(), || {
                    vstack(vec![
                        checkbox(self.perspective.clone(), "使用 3D 视角").key("perspective"),
                        picker(self.quality.clone(), &QUALITIES).key("quality-picker"),
                    ])
                    .spacing(8.0)
                    .align(Align::Start)
                    .key("adv-content")
                })
                .key("advanced"),
                spacer(),
                text("提示：Picker 弹层由运行时绘制，可用 --click 点击触发器后 --shot 查看选中行 ✓ / 悬停高亮。")
                    .font_size(13.0)
                    .fg(MUTED)
                    .wrap(true),
            ])
            .spacing(10.0),
        )
        .key("form-panel")
        .padding(16.0)
        .width(340.0);

        // ------------------------------------------------------------ right: progress / gauge
        let meters = hstack(vec![
            vstack(vec![
                text("进度与仪表").font_size(20.0).font_weight(FontWeight::SemiBold),
                progress(download)
                    .key("download-progress")
                    .label("下载进度")
                    .animation(SpringSpec::snappy(0.4)),
                progress(upload).key("upload-progress"),
                text("progress / progress_ring 带 .animation 时数值变化走弹簧")
                    .font_size(13.0)
                    .fg(MUTED),
            ])
            .spacing(10.0)
            .align(Align::Start)
            .flex(1.0),
            progress_ring(download, 52.0)
                .key("ring")
                .animation(SpringSpec::snappy(0.4)),
            gauge(charge).key("charge-gauge").label("电量"),
            gauge(data_flow).key("flow-gauge").label("流量"),
        ])
        .spacing(18.0)
        .align(Align::Center);

        let meters_panel = card(
            vstack(vec![
                meters,
                divider(),
                hstack(vec![
                    text("环形进度 52dp").font_size(13.0).fg(MUTED),
                    spacer(),
                    text("Gauge 270° 弧 + 中心百分比读数").font_size(13.0).fg(MUTED),
                ])
                .align(Align::Center),
            ])
            .spacing(10.0)
            .align(Align::Start),
        )
        .key("meters-panel")
        .padding(16.0);

        // ------------------------------------------------------------ right: charts
        let bar = vstack(vec![
            text("柱状图 BarChart（带正负基线）")
                .font_size(13.0)
                .font_weight(FontWeight::Medium)
                .fg(MUTED),
            bar_chart(&[4.0, 7.0, 3.0, 9.0, 6.0, 11.0, 5.0])
                .key("bar")
                .frame(220.0, 96.0),
        ])
        .spacing(6.0)
        .align(Align::Start);

        let area = vstack(vec![
            text("面积图 AreaChart")
                .font_size(13.0)
                .font_weight(FontWeight::Medium)
                .fg(MUTED),
            area_chart(&[2.0, 5.0, 4.0, 8.0, 6.0, 9.0, 7.0, 11.0])
                .key("area")
                .frame(220.0, 96.0)
                .fg(GREEN),
        ])
        .spacing(6.0)
        .align(Align::Start);

        let donut = vstack(vec![
            text("环形图 DonutChart")
                .font_size(13.0)
                .font_weight(FontWeight::Medium)
                .fg(MUTED),
            donut_chart(&[38.0, 26.0, 18.0, 12.0, 6.0])
                .key("donut")
                .frame(104.0, 104.0),
        ])
        .spacing(6.0)
        .align(Align::Start);

        let sparks = vstack(vec![
            text("迷你趋势 Sparkline")
                .font_size(13.0)
                .font_weight(FontWeight::Medium)
                .fg(MUTED),
            sparkline(&[3.0, 5.0, 4.0, 7.0, 6.0, 9.0, 8.0, 12.0, 10.0, 13.0])
                .key("spark-a")
                .width(300.0)
                .height(38.0),
            sparkline(&[9.0, 7.0, 8.0, 5.0, 6.0, 4.0, 5.0, 3.0, 4.0, 2.0])
                .key("spark-b")
                .width(300.0)
                .height(32.0)
                .fg(AMBER),
            text("图表族统一接受 &[f32]：空 / 单值 / 负数 / 全零 / NaN 不 panic（内部归一化）")
                .font_size(13.0)
                .fg(MUTED)
                .wrap(true),
        ])
        .spacing(8.0)
        .align(Align::Start)
        .flex(1.0);

        let charts_panel = card(
            vstack(vec![
                text("图表（Swift Charts 风格）")
                    .font_size(20.0)
                    .font_weight(FontWeight::SemiBold),
                hstack(vec![bar, area]).spacing(16.0).align(Align::Center),
                divider(),
                hstack(vec![donut, sparks]).spacing(18.0).align(Align::Start),
            ])
            .spacing(10.0)
            .align(Align::Start),
        )
        .key("charts-panel")
        .padding(16.0)
        .flex(1.0);

        let right = vstack(vec![meters_panel, charts_panel])
            .spacing(14.0)
            .flex(1.0);

        vstack(vec![
            header,
            hstack(vec![left, right])
                .spacing(16.0)
                .align(Align::Stretch)
                .flex(1.0),
        ])
        .spacing(14.0)
        .padding(20.0)
        .align(Align::Start)
    }
}

fn main() {
    launch::<WidgetsApp>(AppOptions {
        title: "GlassUI · Declarative Widgets".into(),
        width: 1120.0,
        height: 760.0,
        min_width: 960.0,
        min_height: 660.0,
        dark: false,
        ..Default::default()
    });
}
