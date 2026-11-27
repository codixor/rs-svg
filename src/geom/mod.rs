use crate::SvgError;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SvgPoint {
    pub x: f32,
    pub y: f32,
}

impl SvgPoint {
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            x: self.x + (other.x - self.x) * t,
            y: self.y + (other.y - self.y) * t,
        }
    }

    #[must_use]
    pub fn distance(self, other: Self) -> f32 {
        let dx = other.x - self.x;
        let dy = other.y - self.y;
        (dx * dx + dy * dy).sqrt()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgSize {
    pub width: f32,
    pub height: f32,
}

impl SvgSize {
    pub fn new(width: f32, height: f32) -> Result<Self, SvgError> {
        if width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 {
            Ok(Self { width, height })
        } else {
            Err(SvgError::InvalidSize)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgViewBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl SvgViewBox {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Result<Self, SvgError> {
        if x.is_finite()
            && y.is_finite()
            && width.is_finite()
            && height.is_finite()
            && width > 0.0
            && height > 0.0
        {
            Ok(Self {
                x,
                y,
                width,
                height,
            })
        } else {
            Err(SvgError::InvalidViewBox)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgBounds {
    pub min: SvgPoint,
    pub max: SvgPoint,
}

impl SvgBounds {
    #[must_use]
    pub fn from_points(points: &[SvgPoint]) -> Option<Self> {
        let mut points = points.iter().copied();
        let first = points.next()?;
        let mut min = first;
        let mut max = first;
        for point in points {
            if point.x < min.x {
                min.x = point.x;
            }
            if point.y < min.y {
                min.y = point.y;
            }
            if point.x > max.x {
                max.x = point.x;
            }
            if point.y > max.y {
                max.y = point.y;
            }
        }
        Some(Self { min, max })
    }

    #[must_use]
    pub fn width(self) -> f32 {
        (self.max.x - self.min.x).max(0.0)
    }

    #[must_use]
    pub fn height(self) -> f32 {
        (self.max.y - self.min.y).max(0.0)
    }

    #[must_use]
    pub fn center(self) -> SvgPoint {
        SvgPoint::new(
            f32::midpoint(self.min.x, self.max.x),
            f32::midpoint(self.min.y, self.max.y),
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgScaleMode {
    Uniform,
    NonUniform,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgNormalizeTransform {
    pub sx: f32,
    pub sy: f32,
    pub tx: f32,
    pub ty: f32,
}

impl SvgNormalizeTransform {
    #[must_use]
    pub fn apply(self, point: SvgPoint) -> SvgPoint {
        SvgPoint::new(point.x * self.sx + self.tx, point.y * self.sy + self.ty)
    }
}

#[must_use]
pub fn saturate_unit(value: f32) -> f32 {
    value.clamp(0.0, 1.0)
}

#[must_use]
pub fn compute_normalize_transform(
    source_bounds: SvgBounds,
    target_view_box: SvgViewBox,
    padding: f32,
    scale_mode: SvgScaleMode,
) -> SvgNormalizeTransform {
    let padding = padding.max(0.0);
    let available_width = (target_view_box.width - 2.0 * padding).max(f32::EPSILON);
    let available_height = (target_view_box.height - 2.0 * padding).max(f32::EPSILON);
    let source_width = source_bounds.width().max(f32::EPSILON);
    let source_height = source_bounds.height().max(f32::EPSILON);
    let (sx, sy) = match scale_mode {
        SvgScaleMode::Uniform => {
            let scale = (available_width / source_width).min(available_height / source_height);
            (scale, scale)
        }
        SvgScaleMode::NonUniform => (
            available_width / source_width,
            available_height / source_height,
        ),
    };

    let source_center = source_bounds.center();
    let target_center = SvgPoint::new(
        target_view_box.x + target_view_box.width * 0.5,
        target_view_box.y + target_view_box.height * 0.5,
    );

    SvgNormalizeTransform {
        sx,
        sy,
        tx: target_center.x - source_center.x * sx,
        ty: target_center.y - source_center.y * sy,
    }
}
