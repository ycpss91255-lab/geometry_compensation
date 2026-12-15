use geometry_compensation_core::mark_offset::{
    compute, ColFeature, ComputeError, Feature, InstanceSelect, MarkResult, MarkSettings, Mask,
    Outcome, OutputFrame, Roi, RowFeature, Scale, ScaleSource, Settings, Status, Target,
};

const W: u32 = 1280;
const H: u32 = 960;
const MARK_SCALE: f64 = 0.1 / 51.0;
const MARK_DX: f64 = 50.0 * MARK_SCALE;
const MARK_DY: f64 = -10.0 * MARK_SCALE;
const EPS: f64 = 1e-9;

fn approx(got: f64, want: f64) {
    assert!(
        (got - want).abs() < EPS,
        "got {got}, want {want} (diff {})",
        got - want
    );
}

fn paint(px: &mut [u8], x0: u32, x1: u32, y0: u32, y1: u32) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            px[(y * W + x) as usize] = 255;
        }
    }
}

fn rect(x0: u32, x1: u32, y0: u32, y1: u32) -> Mask {
    let mut px = vec![0u8; (W * H) as usize];
    paint(&mut px, x0, x1, y0, y1);
    Mask::new(W, H, px).expect("valid mask")
}

fn empty() -> Mask {
    Mask::new(W, H, vec![0u8; (W * H) as usize]).expect("valid mask")
}

fn mark() -> Mask {
    rect(700, 800, 380, 430)
}

fn mark_b_mask() -> Mask {
    rect(700, 800, 200, 250)
}

fn some(masks: &[Mask]) -> Option<&[Mask]> {
    Some(masks)
}

fn mark_settings() -> MarkSettings {
    MarkSettings {
        enabled: true,
        roi: Roi { x: 0..W, y: 0..H },
        instance_select: InstanceSelect::Union,
        min_extent_px: 20,
        feature: Feature {
            row: RowFeature::BboxCenter,
            col: ColFeature::BboxCenter,
        },
        target: Target {
            row_px: 415.0,
            col_px: 700.0,
            offset_x_opt_m: 0.0,
            offset_y_opt_m: 0.0,
        },
        scale: Scale {
            source: ScaleSource::KnownHeight,
            known_height_m: Some(0.1),
            known_width_m: None,
            fixed_m_per_px: None,
        },
    }
}

fn disabled_b() -> MarkSettings {
    MarkSettings {
        enabled: false,
        ..mark_settings()
    }
}

fn settings_a(a: MarkSettings) -> Settings {
    Settings {
        mark_a: a,
        mark_b: disabled_b(),
    }
}

fn run(s: &Settings, frame: OutputFrame, a: &[Mask], b: Option<&[Mask]>) -> Outcome {
    compute(s, frame, a, b).expect("valid settings")
}

fn check_both(
    s: &Settings,
    a: &[Mask],
    b: Option<&[Mask]>,
    idx: usize,
    dx_opt: f64,
    dy_opt: f64,
) -> (Outcome, Outcome) {
    let opt = run(s, OutputFrame::Optical, a, b);
    let body = run(s, OutputFrame::Body, a, b);
    assert_eq!(opt.status, Status::Ok, "optical: {}", opt.reason);
    assert_eq!(body.status, Status::Ok, "body: {}", body.reason);
    assert_eq!(opt.marks.len(), body.marks.len());
    let o: &MarkResult = &opt.marks[idx];
    approx(o.dx, dx_opt);
    approx(o.dy, dy_opt);
    assert!(o.dz.is_nan(), "optical dz is not computed in v2 -> NaN");
    for (o, bd) in opt.marks.iter().zip(&body.marks) {
        assert!(
            bd.dx.is_nan(),
            "body dx (= z_opt) is not computed in v2 -> NaN"
        );
        approx(bd.dy, -o.dx);
        approx(bd.dz, -o.dy);
        approx(bd.scale_m_per_px, o.scale_m_per_px);
        approx(bd.feature_row_px, o.feature_row_px);
        approx(bd.feature_col_px, o.feature_col_px);
    }
    (opt, body)
}

#[test]
fn mark_above_target_center_feature() {
    let s = settings_a(mark_settings());
    let (opt, body) = check_both(&s, &[mark()], None, 0, MARK_DX, MARK_DY);
    approx(body.marks[0].dz, -MARK_DY);
    approx(body.marks[0].dy, -MARK_DX);
    assert_eq!(opt.reason, "");
    let m = &opt.marks[0];
    approx(m.scale_m_per_px, MARK_SCALE);
    approx(m.feature_row_px, 405.0);
    approx(m.feature_col_px, 750.0);
}

#[test]
fn offset_y_opt_is_added_in_optical() {
    let mut a = mark_settings();
    a.target.offset_y_opt_m = 0.01;
    let (_, body) = check_both(&settings_a(a), &[mark()], None, 0, MARK_DX, MARK_DY + 0.01);
    approx(body.marks[0].dz, -MARK_DY - 0.01);
}

#[test]
fn offset_x_opt_is_added_in_optical() {
    let mut a = mark_settings();
    a.target.offset_x_opt_m = -0.05;
    let (_, body) = check_both(&settings_a(a), &[mark()], None, 0, MARK_DX - 0.05, MARK_DY);
    approx(body.marks[0].dy, -MARK_DX + 0.05);
}

#[test]
fn row_feature_bbox_top() {
    let mut a = mark_settings();
    a.feature.row = RowFeature::BboxTop;
    let (opt, _) = check_both(
        &settings_a(a),
        &[mark()],
        None,
        0,
        MARK_DX,
        -35.0 * MARK_SCALE,
    );
    approx(opt.marks[0].feature_row_px, 380.0);
}

#[test]
fn row_feature_bbox_bottom() {
    let mut a = mark_settings();
    a.feature.row = RowFeature::BboxBottom;
    let (opt, _) = check_both(
        &settings_a(a),
        &[mark()],
        None,
        0,
        MARK_DX,
        15.0 * MARK_SCALE,
    );
    approx(opt.marks[0].feature_row_px, 430.0);
}

#[test]
fn col_feature_bbox_left_and_right() {
    let mut a = mark_settings();
    a.target.col_px = 650.0;
    a.feature.col = ColFeature::BboxLeft;
    let (opt, _) = check_both(&settings_a(a.clone()), &[mark()], None, 0, MARK_DX, MARK_DY);
    approx(opt.marks[0].feature_col_px, 700.0);
    a.feature.col = ColFeature::BboxRight;
    let (opt, _) = check_both(
        &settings_a(a),
        &[mark()],
        None,
        0,
        150.0 * MARK_SCALE,
        MARK_DY,
    );
    approx(opt.marks[0].feature_col_px, 800.0);
}

#[test]
fn centroid_is_the_mean_foreground_row_and_column_not_the_bbox_center() {
    let mut px = vec![0u8; (W * H) as usize];
    paint(&mut px, 700, 709, 380, 430);
    paint(&mut px, 710, 800, 430, 430);
    let m = Mask::new(W, H, px).unwrap();
    let n = 510.0 + 91.0;
    let v = (510.0 * 405.0 + 91.0 * 430.0) / n;
    let u = (510.0 * 704.5 + 91.0 * 755.0) / n;
    let mut a = mark_settings();
    a.feature.row = RowFeature::Centroid;
    a.feature.col = ColFeature::Centroid;
    let (opt, _) = check_both(
        &settings_a(a),
        &[m],
        None,
        0,
        MARK_SCALE * (u - 700.0),
        MARK_SCALE * (v - 415.0),
    );
    approx(opt.marks[0].feature_row_px, v);
    approx(opt.marks[0].feature_col_px, u);
}

#[test]
fn known_height_counts_ten_rows_including_both_endpoints() {
    let mut a = mark_settings();
    a.min_extent_px = 5;
    let m = rect(700, 800, 400, 409);
    let (opt, _) = check_both(&settings_a(a), &[m], None, 0, 0.5, -0.105);
    approx(opt.marks[0].scale_m_per_px, 0.01);
}

#[test]
fn known_width_counts_ten_columns_including_both_endpoints() {
    let mut a = mark_settings();
    a.min_extent_px = 5;
    a.scale = Scale {
        source: ScaleSource::KnownWidth,
        known_height_m: None,
        known_width_m: Some(0.1),
        fixed_m_per_px: None,
    };
    let m = rect(700, 709, 380, 430);
    let (opt, _) = check_both(&settings_a(a), &[m], None, 0, 0.045, -0.1);
    approx(opt.marks[0].scale_m_per_px, 0.01);
}

#[test]
fn scale_known_width() {
    let scale = 0.2 / 101.0;
    let mut a = mark_settings();
    a.scale = Scale {
        source: ScaleSource::KnownWidth,
        known_height_m: None,
        known_width_m: Some(0.2),
        fixed_m_per_px: None,
    };
    let (opt, _) = check_both(
        &settings_a(a),
        &[mark()],
        None,
        0,
        50.0 * scale,
        -10.0 * scale,
    );
    approx(opt.marks[0].scale_m_per_px, scale);
}

#[test]
fn scale_fixed() {
    let mut a = mark_settings();
    a.scale = Scale {
        source: ScaleSource::Fixed,
        known_height_m: None,
        known_width_m: None,
        fixed_m_per_px: Some(0.004),
    };
    let (opt, _) = check_both(&settings_a(a), &[mark()], None, 0, 0.2, -0.04);
    approx(opt.marks[0].scale_m_per_px, 0.004);
}

#[test]
fn scale_known_height_follows_the_mask_size() {
    let m = rect(700, 900, 350, 430);
    let scale = 0.1 / 81.0;
    let (opt, _) = check_both(
        &settings_a(mark_settings()),
        &[m],
        None,
        0,
        100.0 * scale,
        -25.0 * scale,
    );
    approx(opt.marks[0].scale_m_per_px, scale);
}

#[test]
fn mark_b_with_scale_from_mark_a() {
    let mut b = mark_settings();
    b.feature.row = RowFeature::BboxBottom;
    b.target.row_px = 241.0;
    b.scale = Scale {
        source: ScaleSource::MarkA,
        known_height_m: None,
        known_width_m: None,
        fixed_m_per_px: None,
    };
    let s = Settings {
        mark_a: mark_settings(),
        mark_b: b,
    };
    let (opt, body) = check_both(
        &s,
        &[mark()],
        some(&[mark_b_mask()]),
        1,
        MARK_DX,
        9.0 * MARK_SCALE,
    );
    assert_eq!(opt.marks.len(), 2, "one result per enabled mark");
    approx(opt.marks[1].scale_m_per_px, MARK_SCALE);
    approx(body.marks[1].dz, -9.0 * MARK_SCALE);
    approx(opt.marks[0].dy, MARK_DY);
}

#[test]
fn mark_b_with_its_own_scale() {
    let mut b = mark_settings();
    b.target.row_px = 230.0;
    b.scale.known_height_m = Some(0.15);
    let scale = 0.15 / 51.0;
    let s = Settings {
        mark_a: mark_settings(),
        mark_b: b,
    };
    let (opt, _) = check_both(
        &s,
        &[mark()],
        some(&[mark_b_mask()]),
        1,
        50.0 * scale,
        -5.0 * scale,
    );
    approx(opt.marks[1].scale_m_per_px, scale);
}

fn legacy_target_term(h_m: f64, h_px: f64, v_c: f64, v_ref: f64, b: f64) -> f64 {
    (h_m / h_px) * (v_c - v_ref) + b
}

fn legacy_bottom_term(k: f64, v_ref_p: f64, ymax_p: f64) -> f64 {
    k * (v_ref_p - ymax_p)
}

#[test]
fn legacy_target_term_is_dy_opt_and_minus_body_dz() {
    let (h_m, v_ref, b) = (0.1, 415.0, 0.035);
    let mut a = mark_settings();
    a.target.row_px = v_ref;
    a.target.offset_y_opt_m = b;
    let want = legacy_target_term(h_m, 51.0, 405.0, v_ref, b);
    approx(want, MARK_DY + b);
    let (opt, body) = check_both(&settings_a(a), &[mark()], None, 0, MARK_DX, want);
    approx(opt.marks[0].dy, want);
    approx(body.marks[0].dz, -want);
}

#[test]
fn legacy_bottom_term_is_minus_dy_opt_and_body_dz() {
    let (k, v_ref_p) = (0.003, 262.0);
    let mut a = mark_settings();
    a.feature.row = RowFeature::BboxBottom;
    a.target.row_px = v_ref_p;
    a.scale = Scale {
        source: ScaleSource::Fixed,
        known_height_m: None,
        known_width_m: None,
        fixed_m_per_px: Some(k),
    };
    let want = legacy_bottom_term(k, v_ref_p, 250.0);
    approx(want, 0.036);
    let (opt, body) = check_both(&settings_a(a), &[mark_b_mask()], None, 0, 0.15, -want);
    approx(opt.marks[0].dy, -want);
    approx(body.marks[0].dz, want);
}

#[test]
fn foreground_outside_the_roi_does_not_count_and_pixels_stay_full_image() {
    let mut a = mark_settings();
    a.roi = Roi {
        x: 640..1280,
        y: 100..600,
    };
    let mut px = vec![0u8; (W * H) as usize];
    paint(&mut px, 700, 800, 380, 430);
    paint(&mut px, 0, 639, 10, 900);
    paint(&mut px, 700, 800, 99, 99);
    paint(&mut px, 700, 800, 600, 600);
    let m = Mask::new(W, H, px).unwrap();
    let (opt, _) = check_both(&settings_a(a), &[m], None, 0, MARK_DX, MARK_DY);
    approx(opt.marks[0].feature_row_px, 405.0);
    approx(opt.marks[0].feature_col_px, 750.0);
}

#[test]
fn row_and_column_zero_are_true_minima() {
    let mut a = mark_settings();
    a.feature.row = RowFeature::BboxTop;
    a.feature.col = ColFeature::BboxLeft;
    a.target.row_px = 0.0;
    a.target.col_px = 0.0;
    let (opt, _) = check_both(&settings_a(a), &[rect(0, 40, 0, 50)], None, 0, 0.0, 0.0);
    approx(opt.marks[0].feature_row_px, 0.0);
    approx(opt.marks[0].feature_col_px, 0.0);
}

#[test]
fn any_non_zero_pixel_is_foreground() {
    let mut px = vec![0u8; (W * H) as usize];
    for y in 380..=430u32 {
        for x in 700..=800u32 {
            px[(y * W + x) as usize] = 1;
        }
    }
    let m = Mask::new(W, H, px).unwrap();
    check_both(
        &settings_a(mark_settings()),
        &[m],
        None,
        0,
        MARK_DX,
        MARK_DY,
    );
}

#[test]
fn mask_rejects_a_pixel_buffer_of_the_wrong_length() {
    assert!(Mask::new(4, 3, vec![0u8; 11]).is_err());
    assert!(Mask::new(4, 3, vec![0u8; 12]).is_ok());
}

#[test]
fn union_takes_the_bbox_of_all_instances() {
    let masks = [rect(700, 900, 380, 430), rect(1000, 1010, 300, 310)];
    let opt = run(
        &settings_a(mark_settings()),
        OutputFrame::Optical,
        &masks,
        None,
    );
    assert_eq!(opt.status, Status::Ok);
    approx(opt.marks[0].feature_row_px, 365.0);
    approx(opt.marks[0].feature_col_px, 855.0);
    approx(opt.marks[0].scale_m_per_px, 0.1 / 131.0);
}

#[test]
fn largest_takes_the_instance_with_the_largest_area_inside_the_roi() {
    let mut a = mark_settings();
    a.instance_select = InstanceSelect::Largest;
    let big = rect(700, 800, 380, 430);
    let small = rect(1000, 1030, 300, 330);
    for masks in [[small.clone(), big.clone()], [big.clone(), small.clone()]] {
        check_both(&settings_a(a.clone()), &masks, None, 0, MARK_DX, MARK_DY);
    }
}

#[test]
fn largest_counts_area_inside_the_roi_only() {
    let mut a = mark_settings();
    a.instance_select = InstanceSelect::Largest;
    a.roi = Roi {
        x: 640..1280,
        y: 0..960,
    };
    let mut px = vec![0u8; (W * H) as usize];
    paint(&mut px, 0, 639, 100, 300);
    paint(&mut px, 640, 642, 100, 101);
    let mostly_outside = Mask::new(W, H, px).unwrap();
    check_both(
        &settings_a(a),
        &[mostly_outside, mark()],
        None,
        0,
        MARK_DX,
        MARK_DY,
    );
}

fn assert_too_small_with_scale(a: MarkSettings, mask: Mask, scale: f64) {
    let r = run(&settings_a(a), OutputFrame::Optical, &[mask], None);
    assert_eq!(r.status, Status::MarkATooSmall);
    let x = &r.marks[0];
    assert!(x.dx.is_nan() && x.dy.is_nan() && x.dz.is_nan());
    approx(x.scale_m_per_px, scale);
}

#[test]
fn single_row_with_known_height_uses_one_pixel_for_scale() {
    assert_too_small_with_scale(mark_settings(), rect(700, 800, 380, 380), 0.1);
}

#[test]
fn single_column_with_known_width_uses_one_pixel_for_scale() {
    let mut a = mark_settings();
    a.scale = Scale {
        source: ScaleSource::KnownWidth,
        known_height_m: None,
        known_width_m: Some(0.2),
        fixed_m_per_px: None,
    };
    assert_too_small_with_scale(a, rect(700, 700, 380, 430), 0.2);
}

#[test]
fn single_pixel_is_valid_when_min_extent_is_zero() {
    let mut a = mark_settings();
    a.min_extent_px = 0;
    let m = rect(701, 701, 414, 414);
    let (opt, _) = check_both(&settings_a(a), &[m], None, 0, 0.1, -0.1);
    approx(opt.marks[0].scale_m_per_px, 0.1);
}

#[test]
fn bbox_height_equal_to_min_extent_is_too_small() {
    let m = rect(700, 800, 380, 399);
    for frame in [OutputFrame::Optical, OutputFrame::Body] {
        let r = run(&settings_a(mark_settings()), frame, &[m.clone()], None);
        assert_eq!(r.status, Status::MarkATooSmall);
        assert!(!r.reason.is_empty());
        let x = &r.marks[0];
        assert!(x.dx.is_nan() && x.dy.is_nan() && x.dz.is_nan());
    }
}

#[test]
fn bbox_height_one_above_min_extent_is_valid() {
    let m = rect(700, 800, 380, 400);
    let s = 0.1 / 21.0;
    check_both(
        &settings_a(mark_settings()),
        &[m],
        None,
        0,
        s * (750.0 - 700.0),
        s * (390.0 - 415.0),
    );
}

#[test]
fn bbox_width_equal_to_min_extent_is_too_small() {
    let m = rect(700, 719, 380, 430);
    let r = run(&settings_a(mark_settings()), OutputFrame::Body, &[m], None);
    assert_eq!(r.status, Status::MarkATooSmall);
    let x = &r.marks[0];
    assert!(x.dx.is_nan() && x.dy.is_nan() && x.dz.is_nan());
}

#[test]
fn bbox_width_one_above_min_extent_is_valid() {
    let ok = rect(700, 720, 380, 430);
    let r = run(&settings_a(mark_settings()), OutputFrame::Body, &[ok], None);
    assert_eq!(r.status, Status::Ok);
}

#[test]
fn mark_b_height_edge() {
    let mut b = mark_settings();
    b.target.row_px = 230.0;
    let s = Settings {
        mark_a: mark_settings(),
        mark_b: b,
    };
    let small = run(
        &s,
        OutputFrame::Body,
        &[mark()],
        some(&[rect(700, 800, 161, 180)]),
    );
    assert_eq!(small.status, Status::MarkBTooSmall);
    assert!(!small.reason.is_empty());
    let x = &small.marks[1];
    assert!(x.dx.is_nan() && x.dy.is_nan() && x.dz.is_nan());
    approx(small.marks[0].dz, -MARK_DY);
    let ok = run(
        &s,
        OutputFrame::Body,
        &[mark()],
        some(&[rect(700, 800, 160, 180)]),
    );
    assert_eq!(ok.status, Status::Ok);
}

fn assert_all_nan(m: &MarkResult) {
    for (name, v) in [
        ("dx", m.dx),
        ("dy", m.dy),
        ("dz", m.dz),
        ("scale_m_per_px", m.scale_m_per_px),
        ("feature_row_px", m.feature_row_px),
        ("feature_col_px", m.feature_col_px),
    ] {
        assert!(v.is_nan(), "{name} = {v}, want NaN (never 0)");
    }
}

#[test]
fn mark_a_not_found_is_nan_never_zero() {
    for frame in [OutputFrame::Optical, OutputFrame::Body] {
        for masks in [vec![empty()], vec![], vec![rect(0, 100, 380, 430)]] {
            let mut a = mark_settings();
            a.roi = Roi {
                x: 640..1280,
                y: 0..960,
            };
            let r = run(&settings_a(a), frame, &masks, None);
            assert_eq!(r.status, Status::MarkANotFound);
            assert!(!r.reason.is_empty());
            assert_eq!(r.marks.len(), 1, "a result for every enabled mark");
            assert_all_nan(&r.marks[0]);
        }
    }
}

#[test]
fn mark_b_not_found_when_enabled() {
    let s = Settings {
        mark_a: mark_settings(),
        mark_b: mark_settings(),
    };
    for b in [some(&[empty()]), some(&[]), None] {
        let r = run(&s, OutputFrame::Body, &[mark()], b);
        assert_eq!(r.status, Status::MarkBNotFound);
        assert!(!r.reason.is_empty());
        assert_eq!(r.marks.len(), 2);
        assert_all_nan(&r.marks[1]);
        approx(r.marks[0].dz, -MARK_DY);
    }
}

#[test]
fn mark_b_disabled_needs_no_input() {
    let r = run(
        &settings_a(mark_settings()),
        OutputFrame::Body,
        &[mark()],
        None,
    );
    assert_eq!(r.status, Status::Ok);
    assert_eq!(r.marks.len(), 1);
    let r = run(
        &settings_a(mark_settings()),
        OutputFrame::Body,
        &[mark()],
        some(&[empty()]),
    );
    assert_eq!(r.status, Status::Ok, "a disabled mark_b input is ignored");
    assert_eq!(r.marks.len(), 1);
}

#[test]
fn mark_b_scale_from_a_failed_mark_a_is_nan() {
    let mut b = mark_settings();
    b.scale = Scale {
        source: ScaleSource::MarkA,
        known_height_m: None,
        known_width_m: None,
        fixed_m_per_px: None,
    };
    let s = Settings {
        mark_a: mark_settings(),
        mark_b: b,
    };
    for a in [empty(), rect(700, 800, 380, 390)] {
        let r = run(&s, OutputFrame::Body, &[a], some(&[mark_b_mask()]));
        assert_ne!(r.status, Status::Ok);
        assert!(r.marks[1].dy.is_nan() && r.marks[1].dz.is_nan());
        assert!(r.marks[1].scale_m_per_px.is_nan());
    }
}

#[test]
fn mark_b_with_its_own_scale_stays_valid_when_mark_a_fails() {
    let s = Settings {
        mark_a: mark_settings(),
        mark_b: mark_settings(),
    };
    let r = run(&s, OutputFrame::Optical, &[empty()], some(&[mark()]));
    assert_eq!(r.status, Status::MarkANotFound);
    assert_all_nan(&r.marks[0]);
    approx(r.marks[1].dx, MARK_DX);
    approx(r.marks[1].dy, MARK_DY);
}

#[test]
fn status_priority() {
    let s = Settings {
        mark_a: mark_settings(),
        mark_b: mark_settings(),
    };
    let tiny = rect(700, 800, 380, 390);
    let tiny_b = rect(700, 800, 150, 160);
    let cases = [
        (empty(), Some(empty()), Status::MarkANotFound),
        (empty(), Some(tiny_b.clone()), Status::MarkANotFound),
        (tiny.clone(), Some(empty()), Status::MarkATooSmall),
        (tiny.clone(), Some(tiny_b.clone()), Status::MarkATooSmall),
        (mark(), Some(empty()), Status::MarkBNotFound),
        (mark(), Some(tiny_b.clone()), Status::MarkBTooSmall),
        (mark(), Some(mark_b_mask()), Status::Ok),
    ];
    for (a, b, want) in cases {
        let b = b.map(|m| vec![m]);
        let r = run(&s, OutputFrame::Body, &[a], b.as_deref());
        assert_eq!(r.status, want);
        assert_eq!(r.reason.is_empty(), want == Status::Ok);
    }
}

#[test]
fn status_codes_are_fixed() {
    assert_eq!(Status::Ok.code(), 0);
    assert_eq!(Status::MarkANotFound.code(), 1);
    assert_eq!(Status::MarkATooSmall.code(), 2);
    assert_eq!(Status::MarkBNotFound.code(), 3);
    assert_eq!(Status::MarkBTooSmall.code(), 4);
}

#[test]
fn output_frame_defaults_to_body() {
    assert_eq!(OutputFrame::default(), OutputFrame::Body);
}

#[test]
fn frame_id_names_the_output_frame() {
    for (input, body) in [
        ("cam_optical_frame", "cam_link"),
        ("sensor_x_optical", "sensor_x"),
    ] {
        assert_eq!(OutputFrame::Optical.frame_id(input, body), input);
        assert_eq!(OutputFrame::Body.frame_id(input, body), body);
    }
}

#[test]
fn body_axes_point_left_and_up() {
    let mut a = mark_settings();
    a.target.row_px = 395.0;
    a.target.col_px = 760.0;
    let (opt, body) = check_both(
        &settings_a(a),
        &[mark()],
        None,
        0,
        -10.0 * MARK_SCALE,
        10.0 * MARK_SCALE,
    );
    assert!(opt.marks[0].dy > 0.0 && opt.marks[0].dx < 0.0);
    assert!(
        body.marks[0].dz < 0.0,
        "mark below target -> body dz negative"
    );
    assert!(
        body.marks[0].dy > 0.0,
        "mark left of target -> body dy positive"
    );
}

fn config_error(s: &Settings) -> String {
    s.validate(W, H)
        .expect_err("invalid settings must be rejected")
        .to_string()
}

fn expect_key(s: &Settings, key: &str) {
    let msg = config_error(s);
    assert!(msg.contains(key), "error {msg:?} does not name {key}");
    let err = compute(s, OutputFrame::Body, &[mark()], some(&[mark_b_mask()]))
        .expect_err("compute rejects invalid settings, never a 0 result");
    assert!(
        err.to_string().contains(key),
        "compute error {err} lacks {key}"
    );
}

fn both_marks() -> Settings {
    Settings {
        mark_a: mark_settings(),
        mark_b: mark_settings(),
    }
}

#[test]
fn synthetic_settings_are_valid() {
    assert!(settings_a(mark_settings()).validate(W, H).is_ok());
    assert!(both_marks().validate(W, H).is_ok());
}

#[test]
fn mark_a_must_be_enabled() {
    let s = settings_a(MarkSettings {
        enabled: false,
        ..mark_settings()
    });
    expect_key(&s, "mark_a.enabled");
}

#[test]
fn mark_a_cannot_take_its_scale_from_mark_a() {
    let mut s = both_marks();
    s.mark_a.scale.source = ScaleSource::MarkA;
    expect_key(&s, "mark_a.scale.source");
}

#[test]
fn known_height_must_be_present_and_positive() {
    for v in [None, Some(0.0), Some(-0.1)] {
        let mut s = both_marks();
        s.mark_a.scale.known_height_m = v;
        expect_key(&s, "mark_a.scale.known_height_m");
        let mut s = both_marks();
        s.mark_b.scale.known_height_m = v;
        expect_key(&s, "mark_b.scale.known_height_m");
    }
}

#[test]
fn known_width_must_be_present_and_positive() {
    for v in [None, Some(0.0), Some(-0.2)] {
        let mut s = both_marks();
        s.mark_a.scale = Scale {
            source: ScaleSource::KnownWidth,
            known_height_m: None,
            known_width_m: v,
            fixed_m_per_px: None,
        };
        expect_key(&s, "mark_a.scale.known_width_m");
    }
}

#[test]
fn fixed_scale_must_be_present_and_positive() {
    for v in [None, Some(0.0), Some(-0.004)] {
        let mut s = both_marks();
        s.mark_b.scale = Scale {
            source: ScaleSource::Fixed,
            known_height_m: None,
            known_width_m: None,
            fixed_m_per_px: v,
        };
        expect_key(&s, "mark_b.scale.fixed_m_per_px");
    }
}

#[test]
fn empty_roi_is_a_config_error() {
    let mut s = both_marks();
    s.mark_a.roi = Roi {
        x: 700..700,
        y: 0..960,
    };
    expect_key(&s, "mark_a.roi");
    let mut s = both_marks();
    s.mark_b.roi = Roi {
        x: 0..1280,
        y: 400..400,
    };
    expect_key(&s, "mark_b.roi");
}

#[test]
fn roi_outside_the_image_is_a_config_error() {
    let mut s = both_marks();
    s.mark_a.roi = Roi {
        x: 0..1281,
        y: 0..960,
    };
    expect_key(&s, "mark_a.roi");
    let mut s = both_marks();
    s.mark_b.roi = Roi {
        x: 0..1280,
        y: 0..961,
    };
    expect_key(&s, "mark_b.roi");
}

#[test]
fn too_small_still_reports_the_diagnostics() {
    let m = rect(700, 800, 380, 399);
    for frame in [OutputFrame::Optical, OutputFrame::Body] {
        let r = run(&settings_a(mark_settings()), frame, &[m.clone()], None);
        assert_eq!(r.status, Status::MarkATooSmall);
        let x = &r.marks[0];
        assert!(x.dx.is_nan() && x.dy.is_nan() && x.dz.is_nan());
        approx(x.scale_m_per_px, 0.005);
        approx(x.feature_row_px, 389.5);
        approx(x.feature_col_px, 750.0);
    }
}

#[test]
fn disabled_mark_b_with_invalid_settings_is_not_an_error() {
    let mut b = disabled_b();
    b.roi = Roi {
        x: 300..300,
        y: 0..2000,
    };
    b.target.row_px = f64::NAN;
    b.target.offset_x_opt_m = f64::INFINITY;
    b.scale = Scale {
        source: ScaleSource::Fixed,
        known_height_m: None,
        known_width_m: None,
        fixed_m_per_px: Some(-0.004),
    };
    let s = Settings {
        mark_a: mark_settings(),
        mark_b: b,
    };
    assert!(s.validate(W, H).is_ok());
    let (opt, _) = check_both(&s, &[mark()], None, 0, MARK_DX, MARK_DY);
    assert_eq!(opt.marks.len(), 1);
}

#[test]
fn largest_with_equal_areas_takes_the_first_instance() {
    let mut a = mark_settings();
    a.instance_select = InstanceSelect::Largest;
    let left = rect(700, 800, 380, 430);
    let right = rect(900, 1000, 380, 430);
    let (opt, _) = check_both(
        &settings_a(a.clone()),
        &[left.clone(), right.clone()],
        None,
        0,
        MARK_DX,
        MARK_DY,
    );
    approx(opt.marks[0].feature_col_px, 750.0);
    let (opt, _) = check_both(
        &settings_a(a),
        &[right, left],
        None,
        0,
        250.0 * MARK_SCALE,
        MARK_DY,
    );
    approx(opt.marks[0].feature_col_px, 950.0);
}

#[test]
fn centroid_counts_only_the_foreground_inside_the_roi() {
    let mut a = mark_settings();
    a.roi = Roi {
        x: 640..1280,
        y: 0..600,
    };
    a.feature.row = RowFeature::Centroid;
    a.feature.col = ColFeature::Centroid;
    let mut px = vec![0u8; (W * H) as usize];
    paint(&mut px, 700, 800, 380, 430);
    paint(&mut px, 0, 639, 0, 959);
    paint(&mut px, 700, 800, 600, 959);
    let m = Mask::new(W, H, px).unwrap();
    let (opt, _) = check_both(&settings_a(a), &[m], None, 0, MARK_DX, MARK_DY);
    approx(opt.marks[0].feature_row_px, 405.0);
    approx(opt.marks[0].feature_col_px, 750.0);
}

const NON_FINITE: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

#[test]
fn non_finite_known_height_is_a_config_error() {
    for v in NON_FINITE {
        let mut s = both_marks();
        s.mark_a.scale.known_height_m = Some(v);
        expect_key(&s, "mark_a.scale.known_height_m");
        let mut s = both_marks();
        s.mark_b.scale.known_height_m = Some(v);
        expect_key(&s, "mark_b.scale.known_height_m");
    }
}

#[test]
fn non_finite_known_width_is_a_config_error() {
    for v in NON_FINITE {
        let mut s = both_marks();
        s.mark_a.scale = Scale {
            source: ScaleSource::KnownWidth,
            known_height_m: None,
            known_width_m: Some(v),
            fixed_m_per_px: None,
        };
        expect_key(&s, "mark_a.scale.known_width_m");
    }
}

#[test]
fn non_finite_fixed_scale_is_a_config_error() {
    for v in NON_FINITE {
        let mut s = both_marks();
        s.mark_b.scale = Scale {
            source: ScaleSource::Fixed,
            known_height_m: None,
            known_width_m: None,
            fixed_m_per_px: Some(v),
        };
        expect_key(&s, "mark_b.scale.fixed_m_per_px");
    }
}

type TargetField = fn(&mut Target) -> &mut f64;

#[test]
fn non_finite_target_is_a_config_error() {
    let fields: [(&str, TargetField); 4] = [
        ("target.row_px", |t| &mut t.row_px),
        ("target.col_px", |t| &mut t.col_px),
        ("target.offset_x_opt_m", |t| &mut t.offset_x_opt_m),
        ("target.offset_y_opt_m", |t| &mut t.offset_y_opt_m),
    ];
    for (field, get) in fields {
        for v in NON_FINITE {
            let mut s = both_marks();
            *get(&mut s.mark_a.target) = v;
            expect_key(&s, &format!("mark_a.{field}"));
            let mut s = both_marks();
            *get(&mut s.mark_b.target) = v;
            expect_key(&s, &format!("mark_b.{field}"));
        }
    }
}

fn small_frame_mark() -> Mask {
    let (w, h) = (640u32, 480u32);
    let mut px = vec![0u8; (w * h) as usize];
    for y in 300..=350u32 {
        for x in 100..=200u32 {
            px[(y * w + x) as usize] = 255;
        }
    }
    Mask::new(w, h, px).unwrap()
}

fn shared_roi_settings(select: InstanceSelect) -> MarkSettings {
    let mut m = mark_settings();
    m.roi = Roi {
        x: 0..640,
        y: 0..480,
    };
    m.instance_select = select;
    m
}

#[test]
fn masks_of_different_sizes_are_an_input_error() {
    let full = rect(100, 200, 300, 350);
    let small = small_frame_mark();
    for select in [InstanceSelect::Union, InstanceSelect::Largest] {
        let s = Settings {
            mark_a: shared_roi_settings(select),
            mark_b: shared_roi_settings(select),
        };
        let cases: [(Vec<Mask>, Vec<Mask>); 5] = [
            (vec![full.clone(), small.clone()], vec![full.clone()]),
            (vec![small.clone(), full.clone()], vec![full.clone()]),
            (vec![full.clone()], vec![small.clone()]),
            (vec![small.clone()], vec![full.clone()]),
            (vec![full.clone()], vec![full.clone(), small.clone()]),
        ];
        for (a, b) in cases {
            for frame in [OutputFrame::Optical, OutputFrame::Body] {
                let r = compute(&s, frame, &a, Some(&b));
                assert!(
                    r.is_err(),
                    "mask sizes {:?} / {:?} must be rejected, got {r:?}",
                    a.len(),
                    b.len()
                );
            }
        }
        assert!(compute(
            &s,
            OutputFrame::Body,
            &[small.clone()],
            Some(&[small.clone()])
        )
        .is_ok());
    }
}

#[test]
fn disabled_mark_b_with_a_different_mask_size_is_ignored() {
    let s = settings_a(mark_settings());
    let b = [small_frame_mark()];
    let (opt, body) = check_both(&s, &[mark()], Some(&b), 0, MARK_DX, MARK_DY);
    assert_eq!(opt.marks.len(), 1);
    assert_eq!(body.marks.len(), 1);
}

fn small_frame_mark_b() -> MarkSettings {
    let mut b = shared_roi_settings(InstanceSelect::Union);
    b.target.row_px = 330.0;
    b.target.col_px = 120.0;
    b
}

#[test]
fn without_mark_a_masks_the_roi_is_checked_against_the_mark_b_size() {
    let b = [small_frame_mark()];
    let ok = Settings {
        mark_a: shared_roi_settings(InstanceSelect::Union),
        mark_b: small_frame_mark_b(),
    };
    for frame in [OutputFrame::Optical, OutputFrame::Body] {
        let r = compute(&ok, frame, &[], Some(&b)).expect("roi fits the mark_b size");
        assert_eq!(r.status, Status::MarkANotFound);
        assert_all_nan(&r.marks[0]);
        approx(r.marks[1].scale_m_per_px, MARK_SCALE);
    }
    let r = compute(&ok, OutputFrame::Optical, &[], Some(&b)).unwrap();
    approx(r.marks[1].dx, 30.0 * MARK_SCALE);
    approx(r.marks[1].dy, -5.0 * MARK_SCALE);

    let mut s = ok.clone();
    s.mark_b.roi = Roi { x: 0..W, y: 0..480 };
    let err =
        compute(&s, OutputFrame::Body, &[], Some(&b)).expect_err("mark_b roi exceeds 640x480");
    assert!(matches!(err, ComputeError::Config(_)), "{err:?}");
    assert!(err.to_string().contains("mark_b.roi"), "{err}");

    let mut s = ok.clone();
    s.mark_a.roi = Roi { x: 0..640, y: 0..H };
    let err =
        compute(&s, OutputFrame::Body, &[], Some(&b)).expect_err("mark_a roi exceeds 640x480");
    assert!(matches!(err, ComputeError::Config(_)), "{err:?}");
    assert!(err.to_string().contains("mark_a.roi"), "{err}");
}
