use geometry_compensation_core::mark_offset::{
    compute, ColFeature, Feature, InstanceSelect, MarkResult, MarkSettings, Mask, OutputFrame, Roi,
    RowFeature, Scale, ScaleSource, Settings, Status, Target,
};

use std::error::Error;
use std::fs;
use std::process::ExitCode;

fn value<'a>(data: &'a str, key: &str) -> Result<&'a str, Box<dyn Error>> {
    data.lines()
        .filter_map(|line| line.split_once('='))
        .find_map(|(name, raw)| (name == key).then_some(raw))
        .ok_or_else(|| format!("missing {key}").into())
}

fn load_mask(path: &str) -> Result<(Mask, Roi), Box<dyn Error>> {
    let data = fs::read_to_string(path)?;
    let width = data.lines().next().ok_or("empty mask")?.len();
    let height = data.lines().count();
    let mut pixels = Vec::new();
    for row in data.lines() {
        if row.len() != width || !row.bytes().all(|b| matches!(b, b'0' | b'1')) {
            return Err("invalid binary mask".into());
        }
        pixels.extend(row.bytes().map(|b| b - b'0'));
    }
    let (width, height) = (width.try_into()?, height.try_into()?);
    let mask = Mask::new(width, height, pixels)?;
    let roi = Roi {
        x: 0..width,
        y: 0..height,
    };
    Ok((mask, roi))
}

fn compare_mark(prefix: &str, mark: MarkResult, expected: &str) -> Result<bool, Box<dyn Error>> {
    let mut passed = true;
    for (field, actual) in [
        ("dx", mark.dx),
        ("dy", mark.dy),
        ("dz", mark.dz),
        ("scale_m_per_px", mark.scale_m_per_px),
        ("feature_row_px", mark.feature_row_px),
        ("feature_col_px", mark.feature_col_px),
    ] {
        let key = format!("{prefix}.{field}");
        let target: f64 = value(expected, &key)?.parse()?;
        let tolerance = if target.is_nan() { 0.0 } else { 1e-9 };
        println!("{key} 實際值={actual} 預期值={target} 容差={tolerance}");
        passed &= if target.is_nan() {
            actual.is_nan()
        } else {
            (actual - target).abs() <= tolerance
        };
    }
    Ok(passed)
}

fn run() -> Result<bool, Box<dyn Error>> {
    let config = fs::read_to_string("example/config.txt")?;
    let expected = fs::read_to_string("example/expected.txt")?;
    let (mask_a, roi) = load_mask("example/mask.txt")?;
    let (mask_b, _) = load_mask("example/mask_b.txt")?;
    let (single_row, _) = load_mask("example/single_row.txt")?;
    let mark_a = MarkSettings {
        enabled: true,
        roi,
        instance_select: InstanceSelect::Union,
        min_extent_px: 1,
        feature: Feature {
            row: RowFeature::BboxCenter,
            col: ColFeature::BboxCenter,
        },
        target: Target {
            row_px: value(&config, "row_px")?.parse()?,
            col_px: value(&config, "col_px")?.parse()?,
            offset_x_opt_m: 0.0,
            offset_y_opt_m: 0.0,
        },
        scale: Scale {
            source: ScaleSource::KnownHeight,
            known_height_m: Some(value(&config, "known_height_m")?.parse()?),
            known_width_m: None,
            fixed_m_per_px: None,
        },
    };
    let mut passed = true;
    for (case, frame, a, b) in [
        ("optical", OutputFrame::Optical, &mask_a, None),
        ("body", OutputFrame::Body, &mask_a, Some(&mask_b)),
        ("single_row", OutputFrame::Optical, &single_row, None),
    ] {
        let settings = Settings {
            mark_a: mark_a.clone(),
            mark_b: MarkSettings {
                enabled: b.is_some(),
                ..mark_a.clone()
            },
        };
        let outcome = compute(
            &settings,
            frame,
            std::slice::from_ref(a),
            b.map(std::slice::from_ref),
        )?;
        let names: &[&str] = if b.is_some() {
            &["mark_a", "mark_b"]
        } else {
            &["mark_a"]
        };
        if outcome.marks.len() != names.len() {
            return Err(format!("{case}: wrong mark count").into());
        }
        for (name, mark) in names.iter().zip(outcome.marks) {
            passed &= compare_mark(&format!("{case}.{name}"), mark, &expected)?;
        }
        let actual = match outcome.status {
            Status::Ok => "OK",
            Status::MarkANotFound => "MARK_A_NOT_FOUND",
            Status::MarkATooSmall => "MARK_A_TOO_SMALL",
            Status::MarkBNotFound => "MARK_B_NOT_FOUND",
            Status::MarkBTooSmall => "MARK_B_TOO_SMALL",
        };
        let key = format!("{case}.status");
        let target = value(&expected, &key)?;
        println!("{key} 實際值={actual} 預期值={target} 容差=0");
        passed &= actual == target;
    }
    Ok(passed)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => {
            println!("E2E PASS");
            ExitCode::SUCCESS
        }
        result => {
            if let Err(error) = result {
                eprintln!("{error}");
            }
            println!("E2E FAIL");
            ExitCode::FAILURE
        }
    }
}
