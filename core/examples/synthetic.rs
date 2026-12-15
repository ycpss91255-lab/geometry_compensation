use geometry_compensation_core::mark_offset::{
    compute, ColFeature, Feature, InstanceSelect, MarkSettings, Mask, OutputFrame, Roi, RowFeature,
    Scale, ScaleSource, Settings, Status, Target,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (width, height) = (1400, 830);
    let (cx, cy) = (700.0, 415.0);
    let mut pixels = vec![0; (width * height) as usize];
    for y in 380..=430 {
        for x in 700..=800 {
            pixels[(y * width + x) as usize] = 1;
        }
    }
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
            row_px: cy,
            col_px: cx,
            offset_x_opt_m: 0.0,
            offset_y_opt_m: 0.0,
        },
        scale: Scale {
            source: ScaleSource::KnownHeight,
            known_height_m: Some(0.102),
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
    println!("optical dx={:.3} m dy={:.3} m", mark.dx, mark.dy);
    Ok(())
}
