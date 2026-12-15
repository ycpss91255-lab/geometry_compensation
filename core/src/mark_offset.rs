use std::fmt;
use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub struct InvalidMask;

impl fmt::Display for InvalidMask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "mask pixel buffer length must equal width * height")
    }
}

impl std::error::Error for InvalidMask {}

#[derive(Debug, Clone, PartialEq)]
pub struct Mask {
    width: u32,
    height: u32,
    px: Vec<u8>,
}

pub(crate) fn pixel_index(width: u32, x: u32, y: u32) -> Option<usize> {
    usize::try_from(u64::from(y) * u64::from(width) + u64::from(x)).ok()
}

impl Mask {
    pub fn new(width: u32, height: u32, px: Vec<u8>) -> Result<Self, InvalidMask> {
        if px.len() as u64 != u64::from(width) * u64::from(height) {
            return Err(InvalidMask);
        }
        Ok(Self { width, height, px })
    }

    fn is_set(&self, x: u32, y: u32) -> bool {
        x < self.width
            && y < self.height
            && pixel_index(self.width, x, y).is_some_and(|i| self.px[i] != 0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Roi {
    pub x: Range<u32>,
    pub y: Range<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceSelect {
    Union,
    Largest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowFeature {
    BboxCenter,
    BboxTop,
    BboxBottom,
    Centroid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColFeature {
    BboxCenter,
    BboxLeft,
    BboxRight,
    Centroid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Feature {
    pub row: RowFeature,
    pub col: ColFeature,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub row_px: f64,
    pub col_px: f64,
    pub offset_x_opt_m: f64,
    pub offset_y_opt_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleSource {
    KnownHeight,
    KnownWidth,
    Fixed,
    MarkA,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    pub source: ScaleSource,
    pub known_height_m: Option<f64>,
    pub known_width_m: Option<f64>,
    pub fixed_m_per_px: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MarkSettings {
    pub enabled: bool,
    pub roi: Roi,
    pub instance_select: InstanceSelect,
    pub min_extent_px: u32,
    pub feature: Feature,
    pub target: Target,
    pub scale: Scale,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub mark_a: MarkSettings,
    pub mark_b: MarkSettings,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConfigError(String);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid setting: {}", self.0)
    }
}

impl std::error::Error for ConfigError {}

#[derive(Debug, Clone, PartialEq)]
pub enum ComputeError {
    Config(ConfigError),
    MaskSizeMismatch {
        expected: (u32, u32),
        found: (u32, u32),
    },
}

impl fmt::Display for ComputeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ComputeError::Config(e) => e.fmt(f),
            ComputeError::MaskSizeMismatch { expected, found } => write!(
                f,
                "invalid input: mask size {}x{} differs from {}x{}",
                found.0, found.1, expected.0, expected.1
            ),
        }
    }
}

impl std::error::Error for ComputeError {}

impl From<ConfigError> for ComputeError {
    fn from(e: ConfigError) -> Self {
        ComputeError::Config(e)
    }
}

fn require_positive(key: String, value: Option<f64>) -> Result<(), ConfigError> {
    match value {
        Some(v) if v.is_finite() && v > 0.0 => Ok(()),
        _ => Err(ConfigError(format!(
            "{key} must be present, finite and > 0"
        ))),
    }
}

impl MarkSettings {
    fn validate(&self, name: &str, size: Option<(u32, u32)>) -> Result<(), ConfigError> {
        if self.roi.x.is_empty() || self.roi.y.is_empty() {
            return Err(ConfigError(format!("{name}.roi is empty")));
        }
        if let Some((width, height)) = size {
            if self.roi.x.end > width || self.roi.y.end > height {
                return Err(ConfigError(format!(
                    "{name}.roi exceeds the image {width}x{height}"
                )));
            }
        }
        let t = &self.target;
        for (field, v) in [
            ("row_px", t.row_px),
            ("col_px", t.col_px),
            ("offset_x_opt_m", t.offset_x_opt_m),
            ("offset_y_opt_m", t.offset_y_opt_m),
        ] {
            if !v.is_finite() {
                return Err(ConfigError(format!("{name}.target.{field} must be finite")));
            }
        }
        match self.scale.source {
            ScaleSource::KnownHeight => require_positive(
                format!("{name}.scale.known_height_m"),
                self.scale.known_height_m,
            ),
            ScaleSource::KnownWidth => require_positive(
                format!("{name}.scale.known_width_m"),
                self.scale.known_width_m,
            ),
            ScaleSource::Fixed => require_positive(
                format!("{name}.scale.fixed_m_per_px"),
                self.scale.fixed_m_per_px,
            ),
            ScaleSource::MarkA if name == "mark_a" => {
                Err(ConfigError(format!("{name}.scale.source cannot be mark_a")))
            }
            ScaleSource::MarkA => Ok(()),
        }
    }
}

impl Settings {
    pub fn validate(&self, width: u32, height: u32) -> Result<(), ConfigError> {
        self.validate_with(Some((width, height)))
    }

    pub fn validate_static(&self) -> Result<(), ConfigError> {
        self.validate_with(None)
    }

    fn validate_with(&self, size: Option<(u32, u32)>) -> Result<(), ConfigError> {
        if !self.mark_a.enabled {
            return Err(ConfigError("mark_a.enabled must be true".into()));
        }
        self.mark_a.validate("mark_a", size)?;
        if self.mark_b.enabled {
            self.mark_b.validate("mark_b", size)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFrame {
    Optical,
    #[default]
    Body,
}

impl OutputFrame {
    pub fn frame_id<'a>(self, input_frame_id: &'a str, body_frame_id: &'a str) -> &'a str {
        match self {
            OutputFrame::Optical => input_frame_id,
            OutputFrame::Body => body_frame_id,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    MarkANotFound,
    MarkATooSmall,
    MarkBNotFound,
    MarkBTooSmall,
}

impl Status {
    pub fn code(self) -> u8 {
        match self {
            Status::Ok => 0,
            Status::MarkANotFound => 1,
            Status::MarkATooSmall => 2,
            Status::MarkBNotFound => 3,
            Status::MarkBTooSmall => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarkResult {
    pub dx: f64,
    pub dy: f64,
    pub dz: f64,
    pub scale_m_per_px: f64,
    pub feature_row_px: f64,
    pub feature_col_px: f64,
}

impl MarkResult {
    fn nan() -> Self {
        Self {
            dx: f64::NAN,
            dy: f64::NAN,
            dz: f64::NAN,
            scale_m_per_px: f64::NAN,
            feature_row_px: f64::NAN,
            feature_col_px: f64::NAN,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub marks: Vec<MarkResult>,
    pub status: Status,
    pub reason: String,
}

#[derive(Debug, Clone, Copy)]
struct Stats {
    count: u64,
    ymin: u32,
    ymax: u32,
    xmin: u32,
    xmax: u32,
    sum_y: f64,
    sum_x: f64,
}

impl Stats {
    fn collect(roi: &Roi, is_set: impl Fn(u32, u32) -> bool) -> Option<Self> {
        let mut s = Stats {
            count: 0,
            ymin: u32::MAX,
            ymax: 0,
            xmin: u32::MAX,
            xmax: 0,
            sum_y: 0.0,
            sum_x: 0.0,
        };
        for y in roi.y.clone() {
            for x in roi.x.clone() {
                if is_set(x, y) {
                    s.count += 1;
                    s.ymin = s.ymin.min(y);
                    s.ymax = s.ymax.max(y);
                    s.xmin = s.xmin.min(x);
                    s.xmax = s.xmax.max(x);
                    s.sum_y += f64::from(y);
                    s.sum_x += f64::from(x);
                }
            }
        }
        (s.count > 0).then_some(s)
    }

    fn select(settings: &MarkSettings, masks: &[Mask]) -> Option<Self> {
        match settings.instance_select {
            InstanceSelect::Union => {
                Self::collect(&settings.roi, |x, y| masks.iter().any(|m| m.is_set(x, y)))
            }
            InstanceSelect::Largest => masks
                .iter()
                .filter_map(|m| Self::collect(&settings.roi, |x, y| m.is_set(x, y)))
                .reduce(|best, s| if s.count > best.count { s } else { best }),
        }
    }
}

enum Failure {
    NotFound,
    TooSmall,
}

struct Measured {
    result: MarkResult,
    failure: Option<Failure>,
}

fn measure(
    settings: &MarkSettings,
    frame: OutputFrame,
    masks: Option<&[Mask]>,
    mark_a_scale: f64,
) -> Measured {
    let Some(stats) = masks.and_then(|m| Stats::select(settings, m)) else {
        return Measured {
            result: MarkResult::nan(),
            failure: Some(Failure::NotFound),
        };
    };
    let h = f64::from(stats.ymax - stats.ymin + 1);
    let w = f64::from(stats.xmax - stats.xmin + 1);
    let n = stats.count as f64;
    let v = match settings.feature.row {
        RowFeature::BboxCenter => (f64::from(stats.ymin) + f64::from(stats.ymax)) / 2.0,
        RowFeature::BboxTop => f64::from(stats.ymin),
        RowFeature::BboxBottom => f64::from(stats.ymax),
        RowFeature::Centroid => stats.sum_y / n,
    };
    let u = match settings.feature.col {
        ColFeature::BboxCenter => (f64::from(stats.xmin) + f64::from(stats.xmax)) / 2.0,
        ColFeature::BboxLeft => f64::from(stats.xmin),
        ColFeature::BboxRight => f64::from(stats.xmax),
        ColFeature::Centroid => stats.sum_x / n,
    };
    let s = match settings.scale.source {
        ScaleSource::KnownHeight => settings.scale.known_height_m.unwrap_or(f64::NAN) / h,
        ScaleSource::KnownWidth => settings.scale.known_width_m.unwrap_or(f64::NAN) / w,
        ScaleSource::Fixed => settings.scale.fixed_m_per_px.unwrap_or(f64::NAN),
        ScaleSource::MarkA => mark_a_scale,
    };
    let min = f64::from(settings.min_extent_px);
    let too_small = h <= min || w <= min;
    let (dx, dy, dz) = if too_small {
        (f64::NAN, f64::NAN, f64::NAN)
    } else {
        let t = &settings.target;
        let dx_opt = s * (u - t.col_px) + t.offset_x_opt_m;
        let dy_opt = s * (v - t.row_px) + t.offset_y_opt_m;
        match frame {
            OutputFrame::Optical => (dx_opt, dy_opt, f64::NAN),
            OutputFrame::Body => (f64::NAN, -dx_opt, -dy_opt),
        }
    };
    Measured {
        result: MarkResult {
            dx,
            dy,
            dz,
            scale_m_per_px: if s.is_finite() { s } else { f64::NAN },
            feature_row_px: v,
            feature_col_px: u,
        },
        failure: too_small.then_some(Failure::TooSmall),
    }
}

pub fn compute(
    settings: &Settings,
    frame: OutputFrame,
    mark_a: &[Mask],
    mark_b: Option<&[Mask]>,
) -> Result<Outcome, ComputeError> {
    let used_b = mark_b.filter(|_| settings.mark_b.enabled).unwrap_or(&[]);
    let mut sizes = mark_a.iter().chain(used_b).map(|m| (m.width, m.height));
    let size = sizes.next();
    if let Some(first) = size {
        if let Some(other) = sizes.find(|s| *s != first) {
            return Err(ComputeError::MaskSizeMismatch {
                expected: first,
                found: other,
            });
        }
    }
    settings.validate_with(size)?;

    let a = measure(&settings.mark_a, frame, Some(mark_a), f64::NAN);
    let a_scale = if a.failure.is_none() {
        a.result.scale_m_per_px
    } else {
        f64::NAN
    };
    let mut status = match a.failure {
        Some(Failure::NotFound) => Status::MarkANotFound,
        Some(Failure::TooSmall) => Status::MarkATooSmall,
        None => Status::Ok,
    };
    let mut marks = vec![a.result];

    if settings.mark_b.enabled {
        let b = measure(&settings.mark_b, frame, mark_b, a_scale);
        if status == Status::Ok {
            status = match b.failure {
                Some(Failure::NotFound) => Status::MarkBNotFound,
                Some(Failure::TooSmall) => Status::MarkBTooSmall,
                None => Status::Ok,
            };
        }
        marks.push(b.result);
    }

    let reason = match status {
        Status::Ok => String::new(),
        Status::MarkANotFound => "mark_a: no foreground inside the roi".into(),
        Status::MarkATooSmall => "mark_a: bbox height or width not above min_extent_px".into(),
        Status::MarkBNotFound => "mark_b: no foreground inside the roi".into(),
        Status::MarkBTooSmall => "mark_b: bbox height or width not above min_extent_px".into(),
    };

    Ok(Outcome {
        marks,
        status,
        reason,
    })
}

#[cfg(test)]
mod tests {
    use super::pixel_index;

    #[test]
    fn pixel_index_at_u32_max() {
        let expected = usize::try_from(u32::MAX).ok();
        assert_eq!(pixel_index(65_536, 65_535, 65_535), expected);
    }

    #[test]
    fn pixel_index_one_past_u32_max() {
        let expected = usize::try_from(1_u64 << 32).ok();
        assert_eq!(pixel_index(65_536, 0, 65_536), expected);
        assert_eq!(pixel_index(u32::MAX, 1, 1), expected);
    }
}
