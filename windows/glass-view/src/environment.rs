//! Inheritable, subtree-scoped `Environment` for `glass-view` (Charter 6.5 & 9.1).
//!
//! Strictly separated from `ThemeConfig`: `ThemeConfig` defines app/product design configuration,
//! while `Environment` propagates inherited context down the view tree with isolated local overrides
//! that never pollute siblings or global state.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::rc::Rc;

use glass_core::{
    ColorEnvironment, ColorF, ColorMode, ContrastPreference, SurfaceRole, ThemeConfig,
    TransparencyPreference,
};

/// Text and layout reading direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LayoutDirection {
    #[default]
    Ltr,
    Rtl,
}

/// Runtime platform capability flags (Charter 6.5 & 13.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlatformCapabilities {
    pub supports_backdrop_blur: bool,
    pub supports_refraction: bool,
    pub supports_ime: bool,
    pub supports_uia: bool,
}

impl Default for PlatformCapabilities {
    fn default() -> Self {
        Self {
            supports_backdrop_blur: true,
            supports_refraction: true,
            supports_ime: true,
            supports_uia: true,
        }
    }
}

/// Subtree-inheritable runtime environment.
#[derive(Clone)]
pub struct Environment {
    pub color: ColorEnvironment,
    pub layout_direction: LayoutDirection,
    pub locale: String,
    pub reduce_motion: bool,
    pub platform: PlatformCapabilities,
    dependencies: HashMap<TypeId, Rc<dyn Any>>,
}

impl std::fmt::Debug for Environment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Environment")
            .field("color", &self.color)
            .field("layout_direction", &self.layout_direction)
            .field("locale", &self.locale)
            .field("reduce_motion", &self.reduce_motion)
            .field("platform", &self.platform)
            .field("dependency_count", &self.dependencies.len())
            .finish()
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self {
            color: ColorEnvironment::default(),
            layout_direction: LayoutDirection::Ltr,
            locale: "en-US".to_string(),
            reduce_motion: false,
            platform: PlatformCapabilities::default(),
            dependencies: HashMap::new(),
        }
    }
}

impl Environment {
    /// Builds a root environment from the active `ThemeConfig` and dark flag.
    pub fn from_theme(theme: &ThemeConfig, dark: bool) -> Self {
        let mut color = ColorEnvironment::from_theme(theme, dark);
        color.color_scheme = if dark {
            ColorMode::Dark
        } else {
            ColorMode::Light
        };
        Self {
            color,
            ..Self::default()
        }
    }

    pub fn with_dark(mut self, dark: bool) -> Self {
        self.color.color_scheme = if dark {
            ColorMode::Dark
        } else {
            ColorMode::Light
        };
        self
    }

    pub fn with_tint(mut self, tint: ColorF) -> Self {
        self.color.tint_override = Some(tint);
        self
    }

    pub fn with_surface(mut self, surface: SurfaceRole) -> Self {
        self.color.surface_context = surface;
        self
    }

    pub fn with_contrast(mut self, contrast: ContrastPreference) -> Self {
        self.color.contrast = contrast;
        self
    }

    pub fn with_transparency(mut self, transparency: TransparencyPreference) -> Self {
        self.color.transparency = transparency;
        self
    }

    pub fn with_reduce_motion(mut self, reduce: bool) -> Self {
        self.reduce_motion = reduce;
        self
    }

    pub fn with_layout_direction(mut self, dir: LayoutDirection) -> Self {
        self.layout_direction = dir;
        self
    }

    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = locale.into();
        self
    }

    /// Inserts a typed shared dependency visible to this subtree (Charter 6.5).
    pub fn set_dependency<T: 'static>(&mut self, value: Rc<T>) {
        self.dependencies.insert(TypeId::of::<T>(), value);
    }

    pub fn with_dependency<T: 'static>(mut self, value: Rc<T>) -> Self {
        self.set_dependency(value);
        self
    }

    /// Resolves a typed shared dependency from the current or ancestor environment.
    pub fn dependency<T: 'static>(&self) -> Option<Rc<T>> {
        self.dependencies
            .get(&TypeId::of::<T>())
            .and_then(|v| Rc::clone(v).downcast::<T>().ok())
    }
}

/// Local subtree environment override closure stored on an `Element`.
pub type EnvironmentModifier = Rc<dyn Fn(&mut Environment)>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtree_environment_override_does_not_pollute_parent_or_siblings() {
        let root = Environment::default();
        let mut child_a = root.clone();
        child_a.color.tint_override = Some(ColorF::from_hex(0x36D167));
        child_a.reduce_motion = true;
        child_a.set_dependency(Rc::new(42u32));

        let child_b = root.clone();

        assert_eq!(child_a.color.tint_override, Some(ColorF::from_hex(0x36D167)));
        assert!(child_a.reduce_motion);
        assert_eq!(child_a.dependency::<u32>().as_deref(), Some(&42));

        // Parent & sibling remain untouched.
        assert_eq!(root.color.tint_override, None);
        assert!(!root.reduce_motion);
        assert_eq!(root.dependency::<u32>(), None);
        assert_eq!(child_b.color.tint_override, None);
        assert_eq!(child_b.dependency::<u32>(), None);
    }
}
