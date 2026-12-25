# Android / KMP (`miuix-glass`) Overlay

This directory exports all **38 modified and added source files** from our merged `compose-miuix-ui/miuix` Liquid Glass fork, without duplicating the full upstream repository or breaking git history.

- **Upstream repository**: `https://github.com/compose-miuix-ui/miuix.git`
- **Base branch**: `main`
- **Base commit**: `07186eb17090a5a4f8e49c4819cf0a4fd5039466`
- **Diff patch**: [miuix-modifications.patch](miuix-modifications.patch)
- **Optical reference**: `https://github.com/big-dictator/LiquidTab.git`

## Known Sync Gaps vs v1.0.0 Locked Spec (`SWIFTUI27_MAPPING.md` / `glass-native`)

1. `LiquidGlassTokens.PanelStrokeRotationDegrees` is still `-45f` (vs locked `0°` pure vertical top/bottom highlight).
2. `LiquidGlassTokens.PillStrokeRotationDegrees` is still `90f` (vs locked `0°`).
3. `ShadowBlurRadius` / `LightShadowAlpha` / `DarkShadowAlpha` are `10.dp / 0.19f / 0.14f` (vs Windows v1.0.0 airy `7.5dp / 0.055 / 0.065`).
4. `GlassEffectContainer` currently provides backdrop/spacing context without GPU polynomial `smin` metaball fusion.
