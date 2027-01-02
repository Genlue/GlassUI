//! SwiftUI 27 design-language scale: **big icons, big bold text, centered top bars**.
//!
//! Single source of truth for the typographic ramp and icon sizes used by the Windows
//! renderer (`glass-ui` controls, `glass-view` declarative layout) and the sample apps.
//! Values are DIP (dp); the engine multiplies by the monitor DPI scale when rasterising.
//!
//! # Global UI scale
//!
//! Every size in this module is a **base** value at [`ui_scale`] `== 1.0` (the 0.9× ramp:
//! body 16 → 14.4 dp, large title 34 → 30.6 dp, control height 38 → 34.2 dp, row glyph
//! 18 → 16.2 dp, …). Layout and drawing read the live sizes through the accessor methods
//! (`TypeScale::body_dp()`, `IconScale::row_dp()`, …), which return `base × ui_scale()`.
//!
//! The factor is process-global: call [`set_ui_scale`] (re-exported by
//! `glass_view::prelude`) before building/drawing, or pass `AppOptions { ui_scale: Some(..) }`
//! / `--ui-scale 0.95` to a `glass-view` app. `1.0` is the default (the current design at
//! 0.9× of the old ramp), `1.1` is 10 % larger, `0.9` is 10 % smaller.
//!
//! Stroke weights ([`IconScale::DEFAULT_STROKE_DP`] / [`IconScale::HEAVY_STROKE_DP`]) are
//! Lucide grid-unit ratios, not dp sizes — they are not scaled by [`ui_scale`] because the
//! rendered stroke already scales with the glyph box (`stroke_w × scale × size`). Every
//! Lucide glyph drawn by `glass_ui::icons::draw_icon` additionally gets the global weight
//! bump [`IconScale::STROKE_BOOST`] (1.25×): the call-site weights (≈1.8–1.95) render as
//! ≈2.25–2.45 grid units, i.e. one notch heavier than Lucide's native 2.0.
//!
//! Design rule (paired with the material rule "embedded content is solid, glass is only a
//! floating flourish"):
//! - Large title: `LARGE_TITLE_BASE_DP` (30.6) — Bold / Heavy, page headers.
//! - Headline (section / card title): `HEADLINE_BASE_DP` (18) — Bold / SemiBold.
//! - Body: `BODY_BASE_DP` (14.4) — the default for every text run.
//! - Caption: `CAPTION_BASE_DP` (11.7).
//! - Icons (Lucide outline set, see `glass_ui::icons`): **icons sit just above their text,
//!   never tower over it.** Sidebar / navigation rows and list rows use `ROW_BASE_DP` (16.2)
//!   beside 13.5 dp labels, toolbar / icon buttons `INLINE_BASE_DP` (16.2) / `TOOLBAR_BASE_DP`
//!   (17.1), button glyphs `BUTTON_GLYPH_BASE_DP` (14.4) inside an 16.2 dp box, and only
//!   empty states / hero marks use the large `LARGE_BASE_DP` (23.4) glyph.

use std::sync::atomic::{AtomicU32, Ordering};

/// Smallest accepted global UI scale factor.
pub const MIN_UI_SCALE: f32 = 0.5;
/// Largest accepted global UI scale factor.
pub const MAX_UI_SCALE: f32 = 2.5;

static UI_SCALE_BITS: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());

/// Process-wide UI scale factor applied to every `TypeScale` / `IconScale` size.
///
/// `1.0` (default) = the base ramp in this module; `1.1` = 10 % larger, `0.9` = 10 % smaller.
/// Reading it is a relaxed atomic load, so layout / draw code can call the accessors freely.
pub fn ui_scale() -> f32 {
    let scale = f32::from_bits(UI_SCALE_BITS.load(Ordering::Relaxed));
    if scale.is_finite() {
        scale.clamp(MIN_UI_SCALE, MAX_UI_SCALE)
    } else {
        1.0
    }
}

/// Sets the process-wide UI scale factor (clamped to [`MIN_UI_SCALE`]..=[`MAX_UI_SCALE`];
/// non-finite or non-positive values are ignored). Takes effect on the next layout / draw.
///
/// Re-exported by `glass_view::prelude`; `glass-view` apps can also pass
/// `AppOptions { ui_scale: Some(..) }` or `--ui-scale <f32>`.
pub fn set_ui_scale(scale: f32) {
    if scale.is_finite() && scale > 0.0 {
        UI_SCALE_BITS.store(scale.clamp(MIN_UI_SCALE, MAX_UI_SCALE).to_bits(), Ordering::Relaxed);
    }
}

/// Typographic ramp (dp). Pair each size with a bold-leaning weight.
///
/// `*_BASE_DP` constants are the values at [`ui_scale`] `== 1.0`; the `*_dp()` methods
/// return `base × ui_scale()` and are what layout / drawing consume.
pub struct TypeScale;

impl TypeScale {
    /// Page-level large title (Bold / Heavy). Base 30.6 (0.9 × contract `large_title_sp` 34).
    pub const LARGE_TITLE_BASE_DP: f32 =
        crate::contract_generated::TYPOGRAPHY_LARGE_TITLE_SP * 0.9;
    /// Sheet / dialog / hero title. Base 25.2 (0.9 × contract `title1_sp` 28).
    pub const TITLE_BASE_DP: f32 = crate::contract_generated::TYPOGRAPHY_TITLE1_SP * 0.9;
    /// Prominent sub-title (e.g. empty-state headline). Base 19.8 (0.9 × contract `title2_sp` 22).
    pub const TITLE2_BASE_DP: f32 = crate::contract_generated::TYPOGRAPHY_TITLE2_SP * 0.9;
    /// Section / card headline (Bold / SemiBold). Base 18.0 (0.9 × contract `title3_sp` 20).
    pub const HEADLINE_BASE_DP: f32 = crate::contract_generated::TYPOGRAPHY_TITLE3_SP * 0.9;
    /// Top-bar / navigation-bar centered title. Base 18.0 (0.9 × contract `title3_sp` 20).
    pub const TOP_BAR_TITLE_BASE_DP: f32 = crate::contract_generated::TYPOGRAPHY_TITLE3_SP * 0.9;
    /// Sub-headline. Base 15.3 (0.9 × contract `headline_sp` 17).
    pub const SUBHEADLINE_BASE_DP: f32 = crate::contract_generated::TYPOGRAPHY_HEADLINE_SP * 0.9;
    /// Default body text. Base 14.4 (0.9 × 16; Windows dense body override above contract `body_sp` 15).
    pub const BODY_BASE_DP: f32 = 14.4;
    /// Control labels (buttons, tabs, segmented items, list rows). Base 13.5 (0.9 × contract `body_sp` 15).
    pub const CALLOUT_BASE_DP: f32 = crate::contract_generated::TYPOGRAPHY_BODY_SP * 0.9;
    /// Captions, helper copy. Base 11.7 (0.9 × 13).
    pub const CAPTION_BASE_DP: f32 = 11.7;
    /// Badges, overline tags, keyboard hints. Base 10.8 (0.9 × 12).
    pub const CAPTION2_BASE_DP: f32 = 10.8;

    /// Height of a standard window top bar (`top_bar(..)`, dp). Base 50.4 (0.9 × 56).
    pub const TOP_BAR_HEIGHT_BASE_DP: f32 = 50.4;
    /// Standard control height for buttons / pickers / fields (dp). Base 34.2 (0.9 × 38).
    pub const CONTROL_HEIGHT_BASE_DP: f32 = 34.2;
    /// Standard icon-button side (dp). Base 34.2 (0.9 × 38).
    pub const ICON_BUTTON_SIDE_BASE_DP: f32 = 34.2;

    /// Page-level large title (Bold / Heavy), scaled by [`ui_scale`].
    #[inline]
    pub fn large_title_dp() -> f32 {
        Self::LARGE_TITLE_BASE_DP * ui_scale()
    }
    /// Sheet / dialog / hero title, scaled by [`ui_scale`].
    #[inline]
    pub fn title_dp() -> f32 {
        Self::TITLE_BASE_DP * ui_scale()
    }
    /// Prominent sub-title, scaled by [`ui_scale`].
    #[inline]
    pub fn title2_dp() -> f32 {
        Self::TITLE2_BASE_DP * ui_scale()
    }
    /// Section / card headline, scaled by [`ui_scale`].
    #[inline]
    pub fn headline_dp() -> f32 {
        Self::HEADLINE_BASE_DP * ui_scale()
    }
    /// Top-bar / navigation-bar centered title, scaled by [`ui_scale`].
    #[inline]
    pub fn top_bar_title_dp() -> f32 {
        Self::TOP_BAR_TITLE_BASE_DP * ui_scale()
    }
    /// Sub-headline, scaled by [`ui_scale`].
    #[inline]
    pub fn subheadline_dp() -> f32 {
        Self::SUBHEADLINE_BASE_DP * ui_scale()
    }
    /// Default body text, scaled by [`ui_scale`].
    #[inline]
    pub fn body_dp() -> f32 {
        Self::BODY_BASE_DP * ui_scale()
    }
    /// Control labels, scaled by [`ui_scale`].
    #[inline]
    pub fn callout_dp() -> f32 {
        Self::CALLOUT_BASE_DP * ui_scale()
    }
    /// Captions / helper copy, scaled by [`ui_scale`].
    #[inline]
    pub fn caption_dp() -> f32 {
        Self::CAPTION_BASE_DP * ui_scale()
    }
    /// Badges / overline tags / keyboard hints, scaled by [`ui_scale`].
    #[inline]
    pub fn caption2_dp() -> f32 {
        Self::CAPTION2_BASE_DP * ui_scale()
    }
    /// Standard window top-bar height, scaled by [`ui_scale`].
    #[inline]
    pub fn top_bar_height_dp() -> f32 {
        Self::TOP_BAR_HEIGHT_BASE_DP * ui_scale()
    }
    /// Standard control height (buttons / pickers / fields), scaled by [`ui_scale`].
    #[inline]
    pub fn control_height_dp() -> f32 {
        Self::CONTROL_HEIGHT_BASE_DP * ui_scale()
    }
    /// Standard icon-button side, scaled by [`ui_scale`].
    #[inline]
    pub fn icon_button_side_dp() -> f32 {
        Self::ICON_BUTTON_SIDE_BASE_DP * ui_scale()
    }
}

/// Icon glyph scale (dp) — balanced against the type ramp so glyphs harmonise with the
/// text they sit beside (a 13.5–14.4 dp label pairs with a 16.2 dp glyph, not a 25–30 dp
/// one).
///
/// Sizes are **box** sizes: the Lucide glyph inside is optically normalised so its ink
/// spans `20/24` of the box (see `glass_ui::icons::INK_FILL`), i.e. a 16.2 dp box draws a
/// ~13.5 dp glyph — the same cap-to-descender span as a 13.5 dp label, with a boosted stroke
/// weight (`STROKE_BOOST = 1.25`) of roughly 1.6 dp at the default scale.
///
/// `*_BASE_DP` constants are the values at [`ui_scale`] `== 1.0`; the `*_dp()` methods
/// return `base × ui_scale()`. Stroke weights ([`Self::DEFAULT_STROKE_DP`] /
/// [`Self::HEAVY_STROKE_DP`]) are Lucide grid-unit ratios and are intentionally not scaled.
pub struct IconScale;

impl IconScale {
    /// Inline glyph inside buttons / labels and the default `GlassIconButton` glyph.
    /// Base 16.2 (0.9 × 18).
    pub const INLINE_BASE_DP: f32 = 16.2;
    /// Top-bar / toolbar glyphs. Base 17.1 (0.9 × 19).
    pub const TOOLBAR_BASE_DP: f32 = 17.1;
    /// Leading glyph of a list row / sidebar navigation row. Base 16.2 (0.9 × 18).
    pub const ROW_BASE_DP: f32 = 16.2;
    /// Large hero glyphs: empty states, page hero marks. Base 23.4 (0.9 × 26).
    pub const LARGE_BASE_DP: f32 = 23.4;
    /// Icon inside a standard text button (the glyph box is slightly larger than the glyph).
    /// Base 14.4 (0.9 × 16).
    pub const BUTTON_GLYPH_BASE_DP: f32 = 14.4;
    /// Square glyph box reserved inside a standard text button. Base 16.2 (0.9 × 18).
    pub const BUTTON_GLYPH_BOX_BASE_DP: f32 = 16.2;
    /// Default glyph size of the declarative `icon(..)` element. Base 16.2 (0.9 × 18).
    pub const DEFAULT_BASE_DP: f32 = 16.2;
    /// Default glyph stroke width, in Lucide's 24 grid units (the set is authored at 2).
    /// Not a dp size: the rendered stroke scales with the glyph box, so this ratio stays 1.9
    /// at every [`ui_scale`].
    pub const DEFAULT_STROKE_DP: f32 = 1.9;
    /// Stroke weight used for the largest glyphs (empty states, hero marks), in Lucide grid
    /// units. Not scaled by [`ui_scale`].
    pub const HEAVY_STROKE_DP: f32 = 1.8;
    /// Global stroke multiplier applied to every Lucide glyph in `glass_ui::icons::draw_icon`
    /// — the single "weight notch" knob for the whole icon set.
    ///
    /// Call sites pass their per-context weight (`stroke_w`, ≈1.8–1.95 grid units, a touch
    /// under Lucide's native 2.0); `draw_icon` multiplies it by this factor, so at 1.25 the
    /// rendered weight is ≈2.25–2.45 grid units — clearly bolder on 14–18 dp glyphs without
    /// closing the counters of dense icons. `1.0` = raw call-site weight (thin default).
    ///
    /// Dimensionless ratio: **not** scaled by [`ui_scale`] (the rendered stroke already grows
    /// with the glyph box, `boost × stroke_w × scale × size` dp).
    pub const STROKE_BOOST: f32 = 1.25;

    /// Inline glyph (buttons / labels), scaled by [`ui_scale`].
    #[inline]
    pub fn inline_dp() -> f32 {
        Self::INLINE_BASE_DP * ui_scale()
    }
    /// Top-bar / toolbar glyphs, scaled by [`ui_scale`].
    #[inline]
    pub fn toolbar_dp() -> f32 {
        Self::TOOLBAR_BASE_DP * ui_scale()
    }
    /// List-row / sidebar-navigation glyph, scaled by [`ui_scale`].
    #[inline]
    pub fn row_dp() -> f32 {
        Self::ROW_BASE_DP * ui_scale()
    }
    /// Large hero glyph, scaled by [`ui_scale`].
    #[inline]
    pub fn large_dp() -> f32 {
        Self::LARGE_BASE_DP * ui_scale()
    }
    /// Button glyph, scaled by [`ui_scale`].
    #[inline]
    pub fn button_glyph_dp() -> f32 {
        Self::BUTTON_GLYPH_BASE_DP * ui_scale()
    }
    /// Square glyph box reserved inside a standard text button, scaled by [`ui_scale`].
    #[inline]
    pub fn button_glyph_box_dp() -> f32 {
        Self::BUTTON_GLYPH_BOX_BASE_DP * ui_scale()
    }
    /// Default declarative `icon(..)` glyph size, scaled by [`ui_scale`].
    #[inline]
    pub fn default_dp() -> f32 {
        Self::DEFAULT_BASE_DP * ui_scale()
    }
}

#[cfg(test)]
mod tests {
    use super::{set_ui_scale, ui_scale, IconScale, TypeScale, MAX_UI_SCALE, MIN_UI_SCALE};

    #[test]
    fn type_ramp_is_strictly_descending_and_bold_scale_sized() {
        let ramp = [
            TypeScale::LARGE_TITLE_BASE_DP,
            TypeScale::TITLE_BASE_DP,
            TypeScale::TITLE2_BASE_DP,
            TypeScale::HEADLINE_BASE_DP,
            TypeScale::SUBHEADLINE_BASE_DP,
            TypeScale::BODY_BASE_DP,
            TypeScale::CALLOUT_BASE_DP,
            TypeScale::CAPTION_BASE_DP,
            TypeScale::CAPTION2_BASE_DP,
        ];
        for pair in ramp.windows(2) {
            assert!(pair[0] > pair[1], "ramp must descend: {pair:?}");
        }
        // SwiftUI 27 ramp anchors, rebased to the 0.9× default (scale 1.0).
        assert!((29.0..=31.5).contains(&TypeScale::LARGE_TITLE_BASE_DP));
        assert!((17.0..=19.0).contains(&TypeScale::HEADLINE_BASE_DP));
        assert!((13.5..=15.5).contains(&TypeScale::BODY_BASE_DP));
        assert!((11.0..=12.5).contains(&TypeScale::CAPTION_BASE_DP));
        assert_eq!(TypeScale::TOP_BAR_TITLE_BASE_DP, TypeScale::HEADLINE_BASE_DP);
    }

    #[test]
    fn icon_scale_harmonises_with_the_text_ramp() {
        // Navigation / list rows and toolbar / icon buttons: 16-18 dp boxes next to 13.5 dp
        // labels (no huge glyphs towering over the text).
        assert!((16.0..=18.0).contains(&IconScale::INLINE_BASE_DP));
        assert!((16.0..=18.0).contains(&IconScale::TOOLBAR_BASE_DP));
        assert!((16.0..=18.0).contains(&IconScale::ROW_BASE_DP));
        assert!((16.0..=18.0).contains(&IconScale::DEFAULT_BASE_DP));
        // Hero / empty-state glyphs: 22-25 dp, still clearly larger than row glyphs.
        assert!((22.0..=25.0).contains(&IconScale::LARGE_BASE_DP));
        assert!(IconScale::LARGE_BASE_DP > IconScale::ROW_BASE_DP);
        // A row glyph never exceeds 1.35x its 13.5 dp label; the default glyph stays close
        // to the 14.4 dp body text; a button glyph fits inside its 16.2 dp box.
        assert!(IconScale::ROW_BASE_DP <= TypeScale::CALLOUT_BASE_DP * 1.35);
        assert!(IconScale::DEFAULT_BASE_DP <= TypeScale::BODY_BASE_DP * 1.2);
        assert!(IconScale::BUTTON_GLYPH_BASE_DP < IconScale::INLINE_BASE_DP);
        assert!(IconScale::BUTTON_GLYPH_BASE_DP < IconScale::BUTTON_GLYPH_BOX_BASE_DP);
        // Stroke weight stays in Lucide's authored range (1.75-2 grid units) and is a
        // grid-unit ratio, not a dp size: it is not scaled by `ui_scale`. The global
        // weight notch makes every glyph render one step heavier (≈1.25× ≈ 2.25–2.45).
        assert!((1.75..=2.0).contains(&IconScale::DEFAULT_STROKE_DP));
        assert!((1.75..=2.0).contains(&IconScale::HEAVY_STROKE_DP));
        assert!((1.2..=1.35).contains(&IconScale::STROKE_BOOST));
    }

    #[test]
    fn ui_scale_multiplies_every_type_and_icon_accessor() {
        // The suite is single-threaded for scale checks: restore 1.0 even on failure.
        struct Restore;
        impl Drop for Restore {
            fn drop(&mut self) {
                set_ui_scale(1.0);
            }
        }
        let _restore = Restore;

        assert_eq!(ui_scale(), 1.0);
        assert!((TypeScale::body_dp() - 14.4).abs() < 1e-5);
        assert!((IconScale::row_dp() - 16.2).abs() < 1e-5);

        set_ui_scale(1.25);
        assert_eq!(ui_scale(), 1.25);
        assert!((TypeScale::body_dp() - 14.4 * 1.25).abs() < 1e-5);
        assert!((TypeScale::control_height_dp() - 34.2 * 1.25).abs() < 1e-5);
        assert!((TypeScale::top_bar_height_dp() - 50.4 * 1.25).abs() < 1e-5);
        assert!((IconScale::default_dp() - 16.2 * 1.25).abs() < 1e-5);
        // Stroke weights are ratios, never scaled.
        assert_eq!(IconScale::DEFAULT_STROKE_DP, 1.9);
        assert_eq!(IconScale::STROKE_BOOST, 1.25);

        // Out-of-range factors are clamped; invalid ones are ignored.
        set_ui_scale(10.0);
        assert_eq!(ui_scale(), MAX_UI_SCALE);
        set_ui_scale(0.01);
        assert_eq!(ui_scale(), MIN_UI_SCALE);
        set_ui_scale(f32::NAN);
        assert_eq!(ui_scale(), MIN_UI_SCALE);
        set_ui_scale(-1.0);
        assert_eq!(ui_scale(), MIN_UI_SCALE);

        set_ui_scale(1.0);
        assert_eq!(ui_scale(), 1.0);
    }
}
