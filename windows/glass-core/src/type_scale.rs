//! SwiftUI 27 design-language scale: **big icons, big bold text, centered top bars**.
//!
//! Single source of truth for the typographic ramp and icon sizes used by the Windows
//! renderer (`glass-ui` controls, `glass-view` declarative layout) and the sample apps.
//! Values are DIP (dp); the engine multiplies by the monitor DPI scale when rasterising.
//!
//! Design rule (paired with the material rule "embedded content is solid, glass is only a
//! floating flourish"):
//! - Large title: `LARGE_TITLE_DP` (34) — Bold / Heavy, page headers.
//! - Headline (section / card title): `HEADLINE_DP` (20) — Bold / SemiBold.
//! - Body: `BODY_DP` (16) — the default for every text run.
//! - Caption: `CAPTION_DP` (13).
//! - Icons (Lucide outline set, see `glass_ui::icons`): **icons sit just above their text,
//!   never tower over it.** Sidebar / navigation rows and list rows use `ROW_DP` (18) beside
//!   15 dp labels, toolbar / icon buttons `INLINE_DP` (18) / `TOOLBAR_DP` (19), button
//!   glyphs `BUTTON_GLYPH_DP` (16) inside an 18 dp box, and only empty states / hero marks
//!   use the large `LARGE_DP` (26) glyph.

/// Typographic ramp (dp). Pair each size with a bold-leaning weight.
pub struct TypeScale;

impl TypeScale {
    /// Page-level large title (Bold / Heavy).
    pub const LARGE_TITLE_DP: f32 = 34.0;
    /// Sheet / dialog / hero title.
    pub const TITLE_DP: f32 = 28.0;
    /// Prominent sub-title (e.g. empty-state headline).
    pub const TITLE2_DP: f32 = 22.0;
    /// Section / card headline (Bold / SemiBold).
    pub const HEADLINE_DP: f32 = 20.0;
    /// Top-bar / navigation-bar centered title.
    pub const TOP_BAR_TITLE_DP: f32 = 20.0;
    /// Sub-headline.
    pub const SUBHEADLINE_DP: f32 = 17.0;
    /// Default body text.
    pub const BODY_DP: f32 = 16.0;
    /// Control labels (buttons, tabs, segmented items, list rows).
    pub const CALLOUT_DP: f32 = 15.0;
    /// Captions, helper copy.
    pub const CAPTION_DP: f32 = 13.0;
    /// Badges, overline tags, keyboard hints.
    pub const CAPTION2_DP: f32 = 12.0;

    /// Height of a standard window top bar (`top_bar(..)`, dp).
    pub const TOP_BAR_HEIGHT_DP: f32 = 56.0;
    /// Standard control height for buttons / pickers / fields (dp).
    pub const CONTROL_HEIGHT_DP: f32 = 38.0;
    /// Standard icon-button side (dp).
    pub const ICON_BUTTON_SIDE_DP: f32 = 38.0;
}

/// Icon glyph scale (dp) — balanced against the type ramp so glyphs harmonise with the
/// text they sit beside (a 15-16 dp label pairs with an 18 dp glyph, not a 25-30 dp one).
///
/// Sizes are **box** sizes: the Lucide glyph inside is optically normalised so its ink
/// spans `20/24` of the box (see `glass_ui::icons::INK_FILL`), i.e. an 18 dp box draws a
/// ~15 dp glyph — the same cap-to-descender span as a 15 dp label, with a stroke weight of
/// roughly 1.4 dp.
pub struct IconScale;

impl IconScale {
    /// Inline glyph inside buttons / labels and the default `GlassIconButton` glyph.
    pub const INLINE_DP: f32 = 18.0;
    /// Top-bar / toolbar glyphs.
    pub const TOOLBAR_DP: f32 = 19.0;
    /// Leading glyph of a list row / sidebar navigation row.
    pub const ROW_DP: f32 = 18.0;
    /// Large hero glyphs: empty states, page hero marks (inside the 56 dp badge).
    pub const LARGE_DP: f32 = 26.0;
    /// Icon inside a standard text button (the glyph box is slightly larger than the glyph).
    pub const BUTTON_GLYPH_DP: f32 = 16.0;
    /// Square glyph box reserved inside a standard text button.
    pub const BUTTON_GLYPH_BOX_DP: f32 = 18.0;
    /// Default glyph size of the declarative `icon(..)` element.
    pub const DEFAULT_DP: f32 = 18.0;
    /// Default glyph stroke width, in Lucide's 24 grid units (the set is authored at 2).
    pub const DEFAULT_STROKE_DP: f32 = 1.9;
    /// Stroke weight used for the largest glyphs (empty states, hero marks).
    pub const HEAVY_STROKE_DP: f32 = 1.8;
}

#[cfg(test)]
mod tests {
    use super::{IconScale, TypeScale};

    #[test]
    fn type_ramp_is_strictly_descending_and_bold_scale_sized() {
        let ramp = [
            TypeScale::LARGE_TITLE_DP,
            TypeScale::TITLE_DP,
            TypeScale::TITLE2_DP,
            TypeScale::HEADLINE_DP,
            TypeScale::SUBHEADLINE_DP,
            TypeScale::BODY_DP,
            TypeScale::CALLOUT_DP,
            TypeScale::CAPTION_DP,
            TypeScale::CAPTION2_DP,
        ];
        for pair in ramp.windows(2) {
            assert!(pair[0] > pair[1], "ramp must descend: {pair:?}");
        }
        // SwiftUI 27 ramp anchors.
        assert!((32.0..=34.0).contains(&TypeScale::LARGE_TITLE_DP));
        assert!((19.0..=21.0).contains(&TypeScale::HEADLINE_DP));
        assert!((15.5..=17.5).contains(&TypeScale::BODY_DP));
        assert!((12.0..=13.5).contains(&TypeScale::CAPTION_DP));
        assert_eq!(TypeScale::TOP_BAR_TITLE_DP, TypeScale::HEADLINE_DP);
    }

    #[test]
    fn icon_scale_harmonises_with_the_text_ramp() {
        // Navigation / list rows and toolbar / icon buttons: 18-20 dp boxes next to 15 dp
        // labels (R8 icon harmonisation — no more 25-30 dp glyphs towering over the text).
        assert!((18.0..=20.0).contains(&IconScale::INLINE_DP));
        assert!((18.0..=20.0).contains(&IconScale::TOOLBAR_DP));
        assert!((18.0..=20.0).contains(&IconScale::ROW_DP));
        assert!((18.0..=20.0).contains(&IconScale::DEFAULT_DP));
        // Hero / empty-state glyphs: 24-28 dp, still clearly larger than row glyphs.
        assert!((24.0..=28.0).contains(&IconScale::LARGE_DP));
        assert!(IconScale::LARGE_DP > IconScale::ROW_DP);
        // A row glyph never exceeds 1.35x its 15 dp label; the default glyph stays close to
        // the 16 dp body text; a button glyph fits inside its 18 dp box.
        assert!(IconScale::ROW_DP <= TypeScale::CALLOUT_DP * 1.35);
        assert!(IconScale::DEFAULT_DP <= TypeScale::BODY_DP * 1.2);
        assert!(IconScale::BUTTON_GLYPH_DP < IconScale::INLINE_DP);
        assert!(IconScale::BUTTON_GLYPH_DP < IconScale::BUTTON_GLYPH_BOX_DP);
        // Stroke weight stays in Lucide's authored range (1.75-2 grid units).
        assert!((1.75..=2.0).contains(&IconScale::DEFAULT_STROKE_DP));
        assert!((1.75..=2.0).contains(&IconScale::HEAVY_STROKE_DP));
    }
}
