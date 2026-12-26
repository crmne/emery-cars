use std::io::{self, Write};

type Color = u32;
const CARBON: Color = 0x171c26;
const BLACK: Color = 0x090d16;
const SEAM: Color = 0x680b1a;
const RED: Color = 0xe71423;
const SCARLET: Color = 0xff3031;

fn profile(t: f64, points: &[(f64, f64)]) -> f64 {
    for (&(a, u), &(b, v)) in points.iter().zip(&points[1..]) {
        if t <= b {
            return u + (v - u) * ((t - a) / (b - a)).max(0.);
        }
    }
    points.last().unwrap().1
}

// Coordinates are mirrored across the centerline. The whole car is sampled
// at cell centers, including the half-cell offsets of the wheel hubs.
fn wheel(dx: f64, dy: f64, z: f64) -> Color {
    let r = dx.hypot(dy);
    if z < 14. || z > 23. || r > 11.65 || (z > 22. && r > 10.9) {
        return 0;
    }
    if r > 8.6 {
        return if z > 22. {
            if r < 9.6 { 0x343744 } else { 0x1f222d }
        } else if (z.floor() as i32) % 3 == 0 {
            0x11151c
        } else {
            0x242630
        };
    }
    if r > 7.75 {
        return if dy > 0. { 0xffdb94 } else { 0xc88849 };
    }
    if r < 1.1 {
        return CARBON;
    }
    // Six radial spokes sit one cell ahead of the brake disc.
    let angle = dy.atan2(dx);
    let spoke = (3. * angle - std::f64::consts::FRAC_PI_2).sin().abs() * r;
    if r < 2.4 || spoke < 2.15 {
        return if dy + dx * 0.4 > 0. {
            0xeeb568
        } else {
            0xbb773d
        };
    }
    if z > 22. {
        return 0;
    }
    if dx < -3. && dy.abs() < 3. {
        return RED;
    }
    if r < 6.4 { 0x404552 } else { BLACK }
}

fn glass(x: f64, y: f64, z: f64) -> Color {
    let streak = x + 0.72 * y + z * 0.64;
    match streak as i32 {
        71..=74 | 97..=98 | 111..=114 => 0x50738a,
        75..=78 | 99..=101 | 115..=116 => 0x385c76,
        _ if y > 32. => 0x345269,
        _ if y > 29. => 0x253f55,
        _ if y > 26. => 0x192f44,
        _ => 0x162c42,
    }
}

fn canopy(x: f64, y: f64, z: f64) -> Color {
    let width = 20.8 - (y - 22.) * 0.44 - ((x - 62.) / 24.).powi(2);
    let top = profile(
        x,
        &[
            (31., 20.),
            (39., 26.),
            (52., 34.5),
            (58., 35.7),
            (68., 35.7),
            (75., 34.),
            (95., 24.),
            (101., 22.),
        ],
    ) - 1.7 * (z / 16.).powi(3);
    if z > width || y > top {
        return 0;
    }
    let front = x < 53. + 0.023 * z * z;
    let back = x > 73. - 0.013 * z * z;
    if z < width - 2.2 {
        if (front || back) && z < 16.9 - (y - 23.) * 0.23 {
            if y < 23. || (back && y < 26.) {
                return CARBON;
            }
            return glass(x, y, z);
        }
    } else {
        let start = 38. + 1.45 * (y - 23.);
        let end = 85. - 1.22 * (y - 24.);
        let border = (x - start).min(end - x).min(top - y - 0.8);
        if border >= 0. && y >= 23. + (x - 60.).max(0.) * 0.10 {
            if border < 1. || (x + 0.24 * (y - 23.) - 67.).abs() < 1. {
                return BLACK;
            }
            return glass(x, y, z);
        }
    }
    if top - y < 1. { SCARLET } else { RED }
}

// Pinch the doors between the flared wheel arches.
fn half_width(x: f64, y: f64, flare: f64) -> f64 {
    let waist = ((x - 37.) / 9.).clamp(0., 1.)
        * ((77. - x) / 10.).clamp(0., 1.)
        * (1. - ((y - 12.) / 5.).abs()).max(0.);
    21.9 - waist * 1.35 + flare * if x < 55. { 1.8 } else { 3. }
        - 0.12 * (15. - y).max(0.)
        - 0.32 * (y - 21.).max(0.)
}

// Combine the longitudinal silhouette with the cross section of the hood
// and the crowns over the wheels. Return height and ridge for the paint.
fn body_top(x: f64, z: f64, flare: f64) -> (f64, f64) {
    let top = profile(
        x,
        &[
            (0., 13.),
            (5., 17.),
            (12., 18.7),
            (32., 21.),
            (40., 22.),
            (68., 22.),
            (85., 24.),
            (103., 23.),
            (111., 24.),
        ],
    );
    let ridge = profile(
        z,
        &[
            (0., 0.),
            (10., -0.6),
            (14., 0.6),
            (19., 1.),
            (21., 0.8),
            (25., -0.8),
        ],
    );
    let bulge = ((x - 7.) / 8.).clamp(0., 1.)
        * ((38. - x) / 6.).clamp(0., 1.)
        * ((7. - z) / 2.).clamp(0., 1.);
    let height = top
        + bulge * 1.6
        + ridge
        + flare * (if x < 55. { 5.4 } else { 2. }) * (z / 16.).min(1.).powi(3);

    (height, ridge)
}

// A recessed grille may explicitly carve air (Some(0)) out of the body.
fn trim(x: f64, y: f64, z: f64, nose: f64, tail: f64) -> Option<Color> {
    if x < nose + 4. {
        let grille = 12.8 - 0.48 * (y - 6.);
        if y <= 12. && (z < grille || (z > 15. && z < 21. && y < 12.)) {
            return Some(if x - nose < 1. {
                0
            } else if y == 6. || (z > 15. && y % 2. == 0.) {
                0x333a47
            } else if (z.floor() + y) % 3. == 0. {
                0x1d2330
            } else {
                BLACK
            });
        }
    }
    // Swept lamps wrap onto the fender tops.
    let lamp = y - 0.22 * (z - 10.);
    if z > 9. && z < 21. && lamp >= 12. && x <= nose + 3.5 {
        return Some(if z > 19. {
            0xff952d
        } else if lamp < 13.3 || (x - nose >= 1. && x - nose < 2.6 && lamp >= 14.) {
            0xe7fcff
        } else {
            0x192433
        });
    }
    if x > tail - 4. {
        let pipe = (z - 15.).hypot(y - 8.).min((z - 19.).hypot(y - 8.));
        if pipe < 2.1 {
            return Some(if pipe < 1.3 { BLACK } else { 0xb7bdca });
        }
        if y <= 9. || (z < 11. && y <= 11.) {
            return Some(if z as i32 % 4 == 0 { 0x343743 } else { CARBON });
        }
        if (16. ..=20.).contains(&y) {
            return Some(if y == 19. && z < 20. {
                0xff3638
            } else if (y == 17. && z > 10.) || (y == 18. && z > 18.) {
                0xff7761
            } else {
                BLACK
            });
        }
        if y >= 23. {
            return Some(CARBON);
        }
    }

    None
}

fn paint(x: f64, y: f64, z: f64, radius: f64, edge: f64, depth: f64, ridge: f64) -> Color {
    if edge < 2. && radius < 14. {
        return if radius < 13.2 { SEAM } else { SCARLET };
    }
    if edge < 2. && x > 35. && x < 76. {
        if y <= 17. && y > 8. + 0.72 * (76. - x) && x > 71. + 0.42 * (17. - y) {
            return if x == 75. { 0x431221 } else { BLACK };
        }
        if y == 20. && (65. ..=69.).contains(&x) {
            return CARBON;
        }
        let door = (x - 40. - 0.18 * (21. - y))
            .abs()
            .min((x - 72. + 0.4 * (21. - y)).abs());
        if y >= 9. && (door < 0.52 || (y == 9. && x > 42. && x < 69.)) {
            return SEAM;
        }
        if x < 40. && y >= 11. && y <= 18. && x > 36. + 0.32 * (18. - y) {
            return CARBON;
        }
    }
    if depth < 2.5 && x > 14. && x < 30. && (6. ..10.).contains(&z) && (x as i32) % 4 < 2 {
        return if x % 4. == 0. { 0x461122 } else { CARBON };
    }
    if depth < 1. && z < 21. {
        return if ridge > 0.85 { 0xff5040 } else { SCARLET };
    }
    if y < 8. {
        0x940e20
    } else if y < 12. + 0.10 * (x - 40.) && edge < 2. {
        0xb10b1d
    } else if y == (17. + 0.08 * (x - 40.)).round() && edge < 2. {
        0xff4639
    } else if y >= 20. {
        0xfa2026
    } else {
        RED
    }
}

fn car(x: f64, y: f64, z: f64) -> Color {
    let dx = if x < 55. { x - 22. } else { x - 89. };
    let radius = dx.hypot(y - 11.5);
    if z >= 14. && radius < 12.8 {
        return wheel(dx, y - 11.5, z);
    }
    if y < 3. {
        return 0;
    }

    // Stalks and two-tone mirror housings.
    if (44. ..=46.).contains(&x) && (23. ..=24.).contains(&y) && (18. ..24.).contains(&z) {
        return CARBON;
    }
    if ((x - 45.) / 2.5).powi(2) + ((z - 23.4) / 2.9).powi(2) + ((y - 25.5) / 1.7).powi(2) < 1. {
        return if x >= 46. {
            0x7796a9
        } else if y == 24. {
            CARBON
        } else {
            SCARLET
        };
    }

    let flare = (1. - (dx / 20.).powi(2)).max(0.);
    let width = half_width(x, y, flare);
    let (height, ridge) = body_top(x, z, flare);
    let nose = 0.009 * z * z + 0.33 * (y - 12.).max(0.);
    let tail = 111. - 0.009 * z * z - 0.35 * (11. - y).max(0.);
    let depth = height - y;
    let edge = width - z;

    // A thin upturned lip spans the rear deck.
    if z < 21. && x > tail - 4. && x <= tail + 1. && y >= 23. && y <= 25. + 0.34 * (x - tail) {
        return if y == 25. { 0x343a45 } else { CARBON };
    }

    if depth < 0. {
        return if y >= 21. { canopy(x, y, z) } else { 0 };
    }
    if x < nose || x > tail || edge < 0. {
        return 0;
    }
    if y <= 5. {
        return if y == 5. && z >= 19. {
            SEAM
        } else if y == 4. {
            0x303641
        } else {
            CARBON
        };
    }

    trim(x, y, z, nose, tail).unwrap_or_else(|| paint(x, y, z, radius, edge, depth, ridge))
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for y in 0..38 {
        for z in 0..52 {
            for x in 0..112 {
                let rgb = car(x as f64, y as f64, (z as f64 - 25.5).abs());
                out.write_all(&rgb.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
