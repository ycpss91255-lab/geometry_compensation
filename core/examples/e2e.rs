use geometry_compensation_core::mark_offset::{
    compute, ColFeature, Feature, InstanceSelect, MarkSettings, Mask, OutputFrame, Roi, RowFeature,
    Scale, ScaleSource, Settings, Status, Target,
};

use std::error::Error;
use std::fs;
use std::process::ExitCode;

fn value(data: &str, key: &str) -> Result<f64, Box<dyn Error>> {
    let raw = data
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(name, _)| *name == key)
        .ok_or_else(|| format!("missing {key}"))?
        .1;
    Ok(raw.parse()?)
}

fn run() -> Result<bool, Box<dyn Error>> {
    let config = fs::read_to_string("example/config.txt")?;
    let expected = fs::read_to_string("example/expected.txt")?;
    let data = fs::read_to_string("example/mask.txt")?;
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
    let mark_a = MarkSettings {
        enabled: true,
        roi: Roi {
            x: 0..width,
            y: 0..height,
        },
        instance_select: InstanceSelect::Union,
        min_extent_px: 1,
        feature: Feature {
            row: RowFeature::BboxCenter,
            col: ColFeature::BboxCenter,
        },
        target: Target {
            row_px: value(&config, "row_px")?,
            col_px: value(&config, "col_px")?,
            offset_x_opt_m: 0.0,
            offset_y_opt_m: 0.0,
        },
        scale: Scale {
            source: ScaleSource::KnownHeight,
            known_height_m: Some(value(&config, "known_height_m")?),
            known_width_m: None,
            fixed_m_per_px: None,
        },
    };
    let settings = Settings {
        mark_b: MarkSettings {
            enabled: false,
            ..mark_a.clone()
        },
        mark_a,
    };
    let outcome = compute(&settings, OutputFrame::Optical, &[mask], None)?;
    if outcome.status != Status::Ok {
        return Err(outcome.reason.into());
    }
    let mark = outcome.marks[0];
    let tolerance = 1e-9;
    let mut passed = true;
    for (name, actual) in [("dx_m", mark.dx), ("dy_m", mark.dy)] {
        let target = value(&expected, name)?;
        println!("{name} 實際值={actual} 預期值={target} 容差={tolerance}");
        passed &= (actual - target).abs() <= tolerance;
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
