//! Generic hit-testing list shared by immediate-mode `glass-ui` components.
//!
//! `HitMap` deliberately knows nothing about the renderer or about maps, lists or any other
//! specific widget: callers push regions while laying out or drawing (in paint order) and
//! query a point later during input handling. Later pushes are treated as being on top, so
//! overlays added after the base content naturally receive the pointer first.

use glass_core::Rect;

/// An ordered list of hit regions mapping a [`Rect`] to a caller-chosen [`Copy`] id.
///
/// Hit tests use [`Rect::contains`] (inclusive on all four edges, matching the rest of the
/// crate) and scan regions in **reverse insertion order**, so the region pushed last among
/// those containing the point wins. That makes "paint order = z-order" work without
/// callers having to sort regions by depth.
///
/// # Example
/// ```
/// use glass_core::Rect;
/// use glass_ui::HitMap;
///
/// let mut hits: HitMap<&'static str> = HitMap::new();
/// hits.push(Rect::new(0.0, 0.0, 100.0, 40.0), "row");
/// hits.push(Rect::new(80.0, 0.0, 60.0, 40.0), "badge");
/// assert_eq!(hits.hit(85.0, 20.0), Some("badge")); // later region wins the overlap
/// assert_eq!(hits.hit(10.0, 20.0), Some("row"));
/// assert_eq!(hits.hit(300.0, 20.0), None);
/// ```
#[derive(Debug, Clone)]
pub struct HitMap<T: Copy> {
    regions: Vec<(Rect, T)>,
}

impl<T: Copy> Default for HitMap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy> HitMap<T> {
    /// Creates an empty hit map.
    #[inline]
    pub fn new() -> Self {
        Self {
            regions: Vec::new(),
        }
    }

    /// Removes every region while keeping the allocated capacity.
    #[inline]
    pub fn clear(&mut self) {
        self.regions.clear();
    }

    /// Appends a hit region. Later pushes sit above earlier ones and win [`HitMap::hit`].
    #[inline]
    pub fn push(&mut self, rect: Rect, id: T) {
        self.regions.push((rect, id));
    }

    /// Returns the id of the top-most (most recently pushed) region containing `(x, y)`.
    ///
    /// Returns `None` when no region contains the point. Regions with non-positive width or
    /// height (collapsed or hidden widgets) never match, even though [`Rect::contains`] is
    /// inclusive on all four edges.
    #[inline]
    pub fn hit(&self, x: f32, y: f32) -> Option<T> {
        self.regions.iter().rev().find_map(|(rect, id)| {
            (rect.w > 0.0 && rect.h > 0.0 && rect.contains(x, y)).then_some(*id)
        })
    }

    /// Removes every region whose id equals `id` (at any depth), preserving the order of
    /// the remaining regions.
    #[inline]
    pub fn remove(&mut self, id: T)
    where
        T: PartialEq,
    {
        self.regions.retain(|(_, region_id)| *region_id != id);
    }

    /// Keeps only regions for which `keep(rect, id)` returns `true`, preserving the
    /// relative order (and therefore the z-order) of the survivors.
    #[inline]
    pub fn retain(&mut self, mut keep: impl FnMut(Rect, T) -> bool) {
        self.regions.retain(|(rect, id)| keep(*rect, *id));
    }

    /// Number of stored regions (including regions that are currently off-screen or have
    /// zero size; hit testing simply never matches those).
    #[inline]
    pub fn len(&self) -> usize {
        self.regions.len()
    }

    /// Returns `true` when no regions are stored.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Id {
        Row(u32),
        Badge,
        Tooltip,
    }

    fn r(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::new(x, y, w, h)
    }

    #[test]
    fn new_and_default_are_empty() {
        let hits = HitMap::<Id>::new();
        assert!(hits.is_empty());
        assert_eq!(hits.len(), 0);
        assert_eq!(hits.hit(0.0, 0.0), None);
        let hits = HitMap::<u32>::default();
        assert!(hits.is_empty());
    }

    #[test]
    fn later_regions_are_hit_before_earlier_overlapping_regions() {
        let mut hits = HitMap::new();
        hits.push(r(0.0, 0.0, 100.0, 40.0), Id::Row(0));
        hits.push(r(60.0, 0.0, 100.0, 40.0), Id::Row(1));
        // Overlap: the second push is on top.
        assert_eq!(hits.hit(70.0, 20.0), Some(Id::Row(1)));
        // Non-overlapping parts still resolve to their own region.
        assert_eq!(hits.hit(10.0, 20.0), Some(Id::Row(0)));
        assert_eq!(hits.hit(150.0, 20.0), Some(Id::Row(1)));
        // Removing the top layer reveals the one underneath.
        hits.remove(Id::Row(1));
        assert_eq!(hits.hit(70.0, 20.0), Some(Id::Row(0)));
        assert_eq!(hits.hit(150.0, 20.0), None);
    }

    #[test]
    fn three_overlapping_layers_resolve_top_down() {
        let mut hits = HitMap::new();
        hits.push(r(0.0, 0.0, 200.0, 200.0), Id::Row(0));
        hits.push(r(40.0, 40.0, 120.0, 120.0), Id::Badge);
        hits.push(r(80.0, 80.0, 40.0, 40.0), Id::Tooltip);
        assert_eq!(hits.hit(100.0, 100.0), Some(Id::Tooltip)); // all three overlap
        assert_eq!(hits.hit(60.0, 60.0), Some(Id::Badge)); // base + badge
        assert_eq!(hits.hit(10.0, 10.0), Some(Id::Row(0))); // base only
                                                            // `retain` removing the top layer keeps the lower layers' order intact.
        hits.retain(|_, id| id != Id::Tooltip);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits.hit(100.0, 100.0), Some(Id::Badge));
        // Removing every layer leaves nothing to hit.
        hits.remove(Id::Badge);
        hits.remove(Id::Row(0));
        assert!(hits.is_empty());
        assert_eq!(hits.hit(100.0, 100.0), None);
    }

    #[test]
    fn hit_outside_every_region_is_none() {
        let mut hits = HitMap::new();
        hits.push(r(10.0, 20.0, 50.0, 30.0), Id::Row(7));
        hits.push(r(-40.0, -40.0, 20.0, 20.0), Id::Badge);
        assert_eq!(hits.hit(9.9, 30.0), None);
        assert_eq!(hits.hit(10.0, 19.9), None);
        assert_eq!(hits.hit(60.1, 30.0), None);
        assert_eq!(hits.hit(30.0, 50.1), None);
        assert_eq!(hits.hit(f32::NAN, 30.0), None);
        // Negative coordinates are fine and the rect edges are inclusive (Rect::contains).
        assert_eq!(hits.hit(-25.0, -25.0), Some(Id::Badge));
        assert_eq!(hits.hit(10.0, 20.0), Some(Id::Row(7)));
        assert_eq!(hits.hit(60.0, 50.0), Some(Id::Row(7)));
    }

    #[test]
    fn clear_and_retain_manage_layers_without_reordering() {
        let mut hits = HitMap::new();
        hits.push(r(0.0, 0.0, 100.0, 10.0), Id::Row(1));
        hits.push(r(0.0, 20.0, 100.0, 10.0), Id::Row(2));
        hits.push(r(0.0, 0.0, 100.0, 10.0), Id::Row(3));
        // Keep only the rows, in insertion order: Row(3) still wins over Row(1) in the overlap.
        hits.retain(|_, id| matches!(id, Id::Row(_)));
        assert_eq!(hits.len(), 3);
        assert_eq!(hits.hit(50.0, 5.0), Some(Id::Row(3)));
        // `retain` sees the rect and id of every region (a geometry-based filter works too).
        hits.retain(|rect, _| rect.y >= 20.0);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits.hit(50.0, 5.0), None);
        assert_eq!(hits.hit(50.0, 25.0), Some(Id::Row(2)));
        // `remove` removes all layers sharing the id.
        hits.push(r(0.0, 0.0, 10.0, 10.0), Id::Row(2));
        hits.remove(Id::Row(2));
        assert!(hits.is_empty());
        assert_eq!(hits.hit(50.0, 25.0), None);
        // `clear` empties the map and it can be reused afterwards.
        hits.push(r(0.0, 0.0, 10.0, 10.0), Id::Badge);
        hits.push(r(0.0, 0.0, 10.0, 10.0), Id::Row(9));
        hits.clear();
        assert_eq!(hits.len(), 0);
        assert!(hits.is_empty());
        assert_eq!(hits.hit(5.0, 5.0), None);
        hits.push(r(0.0, 0.0, 10.0, 10.0), Id::Row(9));
        assert_eq!(hits.hit(5.0, 5.0), Some(Id::Row(9)));
    }

    #[test]
    fn zero_sized_regions_never_match_and_debug_clone_work() {
        let mut hits = HitMap::new();
        hits.push(r(10.0, 10.0, 0.0, 20.0), Id::Badge);
        hits.push(r(10.0, 10.0, 20.0, 0.0), Id::Tooltip);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits.hit(10.0, 10.0), None);
        hits.push(r(10.0, 10.0, 20.0, 20.0), Id::Row(4));
        let copy = hits.clone();
        assert_eq!(copy.len(), 3);
        assert_eq!(copy.hit(15.0, 15.0), Some(Id::Row(4)));
        assert!(format!("{:?}", copy).contains("HitMap"));
    }
}
