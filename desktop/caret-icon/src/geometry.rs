//! Pure, integer-only placement rules for the caret icon.

use std::fmt;

/// A point in physical screen pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// A rectangle in physical screen pixels. `width` and `height` are non-negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// Returns whether two non-degenerate rectangles overlap.
    ///
    /// Touching edges are not overlap. The arithmetic uses `i64` so negative
    /// multi-monitor origins and extreme coordinates cannot overflow.
    pub fn intersects(self, other: Self) -> bool {
        let self_right = i64::from(self.x) + i64::from(self.width);
        let self_bottom = i64::from(self.y) + i64::from(self.height);
        let other_right = i64::from(other.x) + i64::from(other.width);
        let other_bottom = i64::from(other.y) + i64::from(other.height);

        i64::from(self.x) < other_right
            && i64::from(other.x) < self_right
            && i64::from(self.y) < other_bottom
            && i64::from(other.y) < self_bottom
    }
}

/// A Windows DPI value. 96 is 100% scaling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dpi(u32);

impl Dpi {
    pub const STANDARD: Self = Self(96);

    /// Creates a DPI value accepted by the placement rules.
    ///
    /// The generous upper bound rejects nonsensical input while allowing all
    /// current Windows scaling levels. Zero is never a valid DPI.
    pub const fn new(value: u32) -> Result<Self, GeometryError> {
        if value == 0 || value > 3840 {
            Err(GeometryError::InvalidDpi)
        } else {
            Ok(Self(value))
        }
    }

    pub const fn get(self) -> u32 {
        self.0
    }

    /// Scales logical pixels to physical pixels, rounding to the nearest pixel.
    pub fn scale(self, logical_pixels: u32) -> Result<u32, GeometryError> {
        let numerator = u64::from(logical_pixels) * u64::from(self.0);
        let physical = (numerator + 48) / 96;
        u32::try_from(physical).map_err(|_| GeometryError::ScaleOverflow)
    }
}

/// Logical sizing for the icon and its preferred gap from the caret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IconOptions {
    pub logical_diameter_px: u32,
    pub logical_gap_px: u32,
}

impl Default for IconOptions {
    fn default() -> Self {
        Self {
            logical_diameter_px: 24,
            logical_gap_px: 8,
        }
    }
}

impl IconOptions {
    pub fn physical_diameter(self, dpi: Dpi) -> Result<u32, GeometryError> {
        let diameter = dpi.scale(self.logical_diameter_px)?;
        if diameter == 0 || diameter > i32::MAX as u32 {
            Err(GeometryError::InvalidIconOptions)
        } else {
            Ok(diameter)
        }
    }

    pub fn physical_gap(self, dpi: Dpi) -> Result<u32, GeometryError> {
        dpi.scale(self.logical_gap_px)
    }
}

/// Host-owned metadata that decides whether the assistant icon may be visible.
///
/// The default is fail-closed: assistance must be explicitly enabled, the caret
/// must be known, the target must be allowed, and the surface must not be
/// sensitive. This crate never derives these facts by reading text or windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VisibilityEligibility {
    pub assistant_enabled: bool,
    pub caret_known: bool,
    pub app_allowed: bool,
    pub sensitive: bool,
}

impl VisibilityEligibility {
    pub const fn is_visible(self) -> bool {
        self.assistant_enabled && self.caret_known && self.app_allowed && !self.sensitive
    }
}

/// Everything the pure placement rule needs for one caret update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IconPlacement {
    /// Caret anchor in physical screen pixels.
    pub anchor: Point,
    /// Monitor work area in physical screen pixels (taskbar excluded by host).
    pub work_area: Rect,
    /// Ghost-text or other overlay rectangle that the icon must not cover.
    /// An empty rectangle is treated as no reservation.
    pub reserved: Option<Rect>,
    pub dpi: Dpi,
    pub eligibility: VisibilityEligibility,
}

impl IconPlacement {
    /// Resolves the icon's physical bounds, or `None` when it must stay hidden.
    ///
    /// The preferred position is to the right of the caret, vertically centred.
    /// If that would overlap `reserved`, the nearest non-overlapping position
    /// inside the work area is selected. If no position fits, the caller should
    /// hide the icon rather than cover the reserved overlay.
    pub fn resolve(self, options: IconOptions) -> Result<Option<Rect>, GeometryError> {
        if !self.eligibility.is_visible() {
            return Ok(None);
        }

        if self.work_area.width <= 0 || self.work_area.height <= 0 {
            return Err(GeometryError::InvalidWorkArea);
        }

        let work_right = i64::from(self.work_area.x) + i64::from(self.work_area.width);
        let work_bottom = i64::from(self.work_area.y) + i64::from(self.work_area.height);
        if work_right > i64::from(i32::MAX) || work_bottom > i64::from(i32::MAX) {
            return Err(GeometryError::InvalidWorkArea);
        }

        let reserved = match self.reserved {
            None => None,
            Some(rect) if rect.width < 0 || rect.height < 0 => {
                return Err(GeometryError::InvalidReservedRectangle);
            }
            Some(rect) if rect.is_empty() => None,
            Some(rect) => Some(rect),
        };

        let diameter = options.physical_diameter(self.dpi)?;
        let gap = options.physical_gap(self.dpi)?;
        let diameter = i64::from(diameter);
        let gap = i64::from(gap);

        if diameter > i64::from(self.work_area.width) || diameter > i64::from(self.work_area.height)
        {
            return Err(GeometryError::WorkAreaTooSmall);
        }

        let min_x = i64::from(self.work_area.x);
        let min_y = i64::from(self.work_area.y);
        let max_x = work_right - diameter;
        let max_y = work_bottom - diameter;
        let anchor_x = i64::from(self.anchor.x);
        let anchor_y = i64::from(self.anchor.y);

        let preferred_x = anchor_x + gap;
        let preferred_y = anchor_y - diameter / 2;

        // For an axis-aligned forbidden rectangle, a nearest feasible point has
        // each coordinate at the preferred point, a work-area edge, or an edge
        // of the forbidden rectangle expanded by the icon diameter. The small
        // cross-product below is therefore complete without a per-pixel scan.
        let mut x_candidates = [0; 7];
        let mut x_len = 0;
        for value in [
            preferred_x,
            min_x,
            max_x,
            anchor_x - gap - diameter,
            anchor_x - diameter / 2,
        ] {
            x_candidates[x_len] = clamp(value, min_x, max_x);
            x_len += 1;
        }

        let mut y_candidates = [0; 8];
        let mut y_len = 0;
        for value in [
            preferred_y,
            min_y,
            max_y,
            anchor_y + gap,
            anchor_y - gap - diameter,
            anchor_y - diameter / 2,
        ] {
            y_candidates[y_len] = clamp(value, min_y, max_y);
            y_len += 1;
        }

        if let Some(rect) = reserved {
            let left = i64::from(rect.x);
            let top = i64::from(rect.y);
            let right = left + i64::from(rect.width);
            let bottom = top + i64::from(rect.height);

            x_candidates[x_len] = clamp(left - diameter, min_x, max_x);
            x_len += 1;
            x_candidates[x_len] = clamp(right, min_x, max_x);
            x_len += 1;

            y_candidates[y_len] = clamp(top - diameter, min_y, max_y);
            y_len += 1;
            y_candidates[y_len] = clamp(bottom, min_y, max_y);
        }

        let mut best: Option<(i128, i64, i64)> = None;
        for &x in &x_candidates[..x_len] {
            for &y in &y_candidates[..y_len] {
                if overlaps(x, y, diameter, reserved) {
                    continue;
                }

                let dx = i128::from(x - preferred_x);
                let dy = i128::from(y - preferred_y);
                let distance = dx * dx + dy * dy;
                if best.map_or(true, |(best_distance, _, _)| distance < best_distance) {
                    best = Some((distance, x, y));
                }
            }
        }

        let (_, x, y) = best.ok_or(GeometryError::NoSpace)?;
        Ok(Some(Rect::new(
            x as i32,
            y as i32,
            diameter as i32,
            diameter as i32,
        )))
    }
}

fn clamp(value: i64, min: i64, max: i64) -> i64 {
    value.max(min).min(max)
}

fn overlaps(x: i64, y: i64, diameter: i64, reserved: Option<Rect>) -> bool {
    let Some(rect) = reserved else {
        return false;
    };

    let right = i64::from(rect.x) + i64::from(rect.width);
    let bottom = i64::from(rect.y) + i64::from(rect.height);
    x < right && i64::from(rect.x) < x + diameter && y < bottom && i64::from(rect.y) < y + diameter
}

/// Pure placement and visibility failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeometryError {
    InvalidDpi,
    ScaleOverflow,
    InvalidIconOptions,
    InvalidWorkArea,
    InvalidReservedRectangle,
    WorkAreaTooSmall,
    NoSpace,
}

impl fmt::Display for GeometryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidDpi => "DPI must be between 1 and 3840",
            Self::ScaleOverflow => "scaled icon size does not fit in a Windows coordinate",
            Self::InvalidIconOptions => {
                "icon diameter must be positive and fit in a Windows coordinate"
            }
            Self::InvalidWorkArea => "monitor work area is empty or outside Windows coordinates",
            Self::InvalidReservedRectangle => "reserved rectangle has a negative size",
            Self::WorkAreaTooSmall => "monitor work area is smaller than the icon",
            Self::NoSpace => "no non-overlapping icon position fits in the monitor work area",
        };
        f.write_str(message)
    }
}

impl std::error::Error for GeometryError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn eligible() -> VisibilityEligibility {
        VisibilityEligibility {
            assistant_enabled: true,
            caret_known: true,
            app_allowed: true,
            sensitive: false,
        }
    }

    fn placement(anchor: Point) -> IconPlacement {
        IconPlacement {
            anchor,
            work_area: Rect::new(0, 0, 1920, 1080),
            reserved: None,
            dpi: Dpi::STANDARD,
            eligibility: eligible(),
        }
    }

    #[test]
    fn dpi_scaling_uses_nearest_physical_pixel() {
        assert_eq!(Dpi::STANDARD.scale(24).unwrap(), 24);
        assert_eq!(Dpi::new(144).unwrap().scale(24).unwrap(), 36);
        assert_eq!(Dpi::new(192).unwrap().scale(24).unwrap(), 48);
        assert_eq!(Dpi::new(144).unwrap().scale(25).unwrap(), 38);
        assert_eq!(
            IconOptions::default()
                .physical_gap(Dpi::new(144).unwrap())
                .unwrap(),
            12
        );
    }

    #[test]
    fn invalid_dpi_and_overflow_are_rejected() {
        assert_eq!(Dpi::new(0), Err(GeometryError::InvalidDpi));
        assert_eq!(Dpi::new(3841), Err(GeometryError::InvalidDpi));
        assert_eq!(
            Dpi::new(3840).unwrap().scale(u32::MAX),
            Err(GeometryError::ScaleOverflow)
        );
    }

    #[test]
    fn unobstructed_icon_is_right_of_caret_and_centered() {
        let options = IconOptions::default();
        let bounds = placement(Point::new(500, 400))
            .resolve(options)
            .unwrap()
            .unwrap();
        assert_eq!(bounds, Rect::new(508, 388, 24, 24));
    }

    #[test]
    fn higher_dpi_scales_diameter_and_gap_together() {
        let mut request = placement(Point::new(500, 400));
        request.dpi = Dpi::new(144).unwrap();
        let bounds = request.resolve(IconOptions::default()).unwrap().unwrap();
        assert_eq!(bounds, Rect::new(512, 382, 36, 36));
    }

    #[test]
    fn right_and_bottom_edges_clamp_to_work_area() {
        let bounds = placement(Point::new(1910, 1070))
            .resolve(IconOptions::default())
            .unwrap()
            .unwrap();
        assert_eq!(bounds, Rect::new(1896, 1056, 24, 24));
    }

    #[test]
    fn left_and_top_edges_clamp_to_work_area() {
        let bounds = placement(Point::new(-20, -10))
            .resolve(IconOptions::default())
            .unwrap()
            .unwrap();
        assert_eq!(bounds, Rect::new(0, 0, 24, 24));
    }

    #[test]
    fn negative_multi_monitor_origin_is_preserved() {
        let mut request = placement(Point::new(-10, 500));
        request.work_area = Rect::new(-1920, 0, 1920, 1080);
        let bounds = request.resolve(IconOptions::default()).unwrap().unwrap();
        assert_eq!(bounds, Rect::new(-24, 488, 24, 24));
    }

    #[test]
    fn reserved_rectangle_moves_icon_to_nearest_free_position() {
        let mut request = placement(Point::new(500, 400));
        request.reserved = Some(Rect::new(500, 380, 100, 40));
        let bounds = request.resolve(IconOptions::default()).unwrap().unwrap();

        assert!(!bounds.intersects(request.reserved.unwrap()));
        assert_eq!(bounds, Rect::new(508, 356, 24, 24));
    }

    #[test]
    fn reserved_rectangle_can_select_the_left_side() {
        let mut request = placement(Point::new(500, 24));
        request.work_area = Rect::new(0, 0, 1920, 48);
        request.reserved = Some(Rect::new(500, 0, 300, 48));
        let bounds = request.resolve(IconOptions::default()).unwrap().unwrap();

        assert!(!bounds.intersects(request.reserved.unwrap()));
        assert_eq!(bounds, Rect::new(476, 12, 24, 24));
    }

    #[test]
    fn touching_reserved_edges_does_not_count_as_overlap() {
        let reserved = Rect::new(100, 100, 50, 50);
        assert!(!Rect::new(150, 110, 24, 24).intersects(reserved));
        assert!(!Rect::new(110, 150, 24, 24).intersects(reserved));
        assert!(Rect::new(149, 110, 24, 24).intersects(reserved));
    }

    #[test]
    fn empty_reserved_rectangle_is_ignored() {
        let mut request = placement(Point::new(500, 400));
        request.reserved = Some(Rect::new(500, 380, 0, 40));
        assert_eq!(
            request.resolve(IconOptions::default()).unwrap(),
            Some(Rect::new(508, 388, 24, 24))
        );
    }

    #[test]
    fn fully_reserved_work_area_has_no_safe_position() {
        let mut request = placement(Point::new(500, 400));
        request.reserved = Some(request.work_area);
        assert_eq!(
            request.resolve(IconOptions::default()),
            Err(GeometryError::NoSpace)
        );
    }

    #[test]
    fn central_reservation_still_leaves_an_edge_position() {
        let mut request = placement(Point::new(4, 4));
        request.work_area = Rect::new(0, 0, 12, 12);
        request.reserved = Some(Rect::new(4, 4, 4, 4));
        let bounds = request
            .resolve(IconOptions {
                logical_diameter_px: 4,
                logical_gap_px: 0,
            })
            .unwrap()
            .unwrap();
        assert!(!bounds.intersects(request.reserved.unwrap()));
        assert!(bounds.x >= request.work_area.x);
        assert!(bounds.y >= request.work_area.y);
        assert!(bounds.x + bounds.width <= request.work_area.x + request.work_area.width);
        assert!(bounds.y + bounds.height <= request.work_area.y + request.work_area.height);
    }

    #[test]
    fn eligibility_defaults_fail_closed() {
        assert!(!VisibilityEligibility::default().is_visible());
        assert!(eligible().is_visible());
    }

    #[test]
    fn every_ineligible_metadata_case_hides_the_icon() {
        let cases = [
            VisibilityEligibility {
                assistant_enabled: false,
                ..eligible()
            },
            VisibilityEligibility {
                caret_known: false,
                ..eligible()
            },
            VisibilityEligibility {
                app_allowed: false,
                ..eligible()
            },
            VisibilityEligibility {
                sensitive: true,
                ..eligible()
            },
        ];

        for eligibility in cases {
            let mut request = placement(Point::new(500, 400));
            request.eligibility = eligibility;
            assert_eq!(request.resolve(IconOptions::default()).unwrap(), None);
        }
    }

    #[test]
    fn invalid_geometry_is_rejected_for_visible_requests() {
        let options = IconOptions::default();

        let mut request = placement(Point::new(0, 0));
        request.work_area = Rect::new(0, 0, 0, 100);
        assert_eq!(
            request.resolve(options),
            Err(GeometryError::InvalidWorkArea)
        );

        let mut request = placement(Point::new(0, 0));
        request.work_area = Rect::new(0, 0, 10, 10);
        assert_eq!(
            request.resolve(options),
            Err(GeometryError::WorkAreaTooSmall)
        );

        let mut request = placement(Point::new(0, 0));
        request.reserved = Some(Rect::new(0, 0, -1, 10));
        assert_eq!(
            request.resolve(options),
            Err(GeometryError::InvalidReservedRectangle)
        );

        let mut request = placement(Point::new(0, 0));
        request.reserved = Some(Rect::new(0, 0, 0, -1));
        assert_eq!(
            request.resolve(options),
            Err(GeometryError::InvalidReservedRectangle)
        );

        assert_eq!(
            placement(Point::new(0, 0)).resolve(IconOptions {
                logical_diameter_px: 0,
                logical_gap_px: 8,
            }),
            Err(GeometryError::InvalidIconOptions)
        );
    }

    #[test]
    fn extreme_negative_coordinates_clamp_without_overflow() {
        let bounds = placement(Point::new(i32::MIN, i32::MIN))
            .resolve(IconOptions::default())
            .unwrap()
            .unwrap();
        assert_eq!(bounds, Rect::new(0, 0, 24, 24));
    }
}
