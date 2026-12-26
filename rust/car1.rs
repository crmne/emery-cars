use std::f32::consts::{FRAC_PI_2, TAU};
use std::io::{self, Write};

type Color = u32;
const BLACK: Color = 0x090d15;
const CARBON: Color = 0x202633;
const EDGE: Color = 0x424957;
const SEAM: Color = 0x630b19;
const RED: Color = 0xed1824;
const LIGHT: Color = 0xff493d;
const SILVER: Color = 0xdce6ee;

fn profile(t: f32, points: &[(f32, f32)]) -> f32 {
    let mut prev = points[0];
    for &(x, y) in &points[1..] {
        if t <= x {
            return prev.1 + (y - prev.1) * (t - prev.0) / (x - prev.0);
        }
        prev = (x, y);
    }
    prev.1
}

fn wheel(dx: f32, dy: f32, z: f32, r: f32) -> Color {
    let angle = dy.atan2(dx);
    if z >= 24. || r > 12. || r + (z - 22.).max(0.) * 0.65 > 12.2 {
        return 0;
    }
    if r > 9.2 {
        return if r > 11.2 {
            if z == 18.5 || z == 21.5 || (angle * 36.).sin() > 0.75 {
                BLACK
            } else {
                CARBON
            }
        } else if r > 10.5 {
            0x292c36
        } else {
            0x151720
        };
    }

    if r > 8.45 {
        return if dy > 0. { SILVER } else { 0x94a2b3 };
    }
    if r < 1.1 {
        return 0xffbd36;
    }
    if r < 2.2 {
        return CARBON;
    }
    // Five swept, forked spokes over a recessed brake disc.
    let pitch = TAU / 5.;
    let phase = (angle - FRAC_PI_2 + r * 0.035 + pitch / 2.).rem_euclid(pitch) - pitch / 2.;
    let spoke = (phase.abs() * r - (r - 3.).max(0.) * 0.32).abs();
    if spoke < 0.54 {
        return if dy > -2. { 0xf1f6fc } else { 0x97aabd };
    }
    if z > 23. {
        return 0;
    }
    if spoke < 1.0 {
        return 0x657185;
    }
    if dx > 4. && dy.abs() < 4. {
        return if dx < 6. { 0xffb620 } else { 0xea560c };
    }
    if r < 7. { 0x303746 } else { BLACK }
}

fn glass(x: f32, y: f32, z: f32, side: bool) -> Color {
    let reflection = if side { x + 1.6 * y } else { z + y * 0.52 };
    match reflection {
        t if side && t > 116. => 0x152338,
        t if side && t > 109. => 0x263e57,
        t if side && t > 106. => 0x527594,
        t if side && t > 98. => 0x36536f,
        _ if side => 0x172b43,
        t if t < 18. => 0x15263d,
        t if t < 24. => 0x213954,
        t if t < 26. => 0x466987,
        t if t < 30. => 0x304f70,
        _ => 0x192b44,
    }
}

// Cross sections narrow toward the roof and sweep back at the windshield corners.
fn canopy(x: f32, y: f32, z: f32) -> Color {
    let h = y - 22.;
    let front = 30. + h * 1.38 + z * z * 0.014;
    let back = 96. - h * 2.15 - z * z * 0.014;
    let width = 20.8 - h * 0.39 - ((x - 56.).abs() - 10.).max(0.) * 0.055;
    let roof = 35.8 - (x - 58.).powi(2) * 0.009 - z * z * 0.006;
    if x < front || x > back || z > width || y > roof {
        return 0;
    }
    if y > 32. && x >= 50. && x <= 68. {
        return if z > 13. {
            LIGHT
        } else if z > 10. {
            RED
        } else {
            0xf82b2a
        };
    }
    if x <= front + 2.5 && z < width - 1.6 {
        return if z > width - 2.7 || h < 1. || y >= 33. {
            BLACK
        } else {
            glass(x, y, z, false)
        };
    }
    if x >= back - 3. && z < 12.5 {
        return if z > 11. || y >= 33. || (x >= 79. && x % 4. < 2.) {
            CARBON
        } else {
            glass(x, y, z, false)
        };
    }
    if x > front + 2. && x < 82. - h * 1.23 && y <= 32. && y >= 23. + (x - 60.).max(0.) * 0.22 {
        return if x < front + 3.5
            || x > 80. - h * 1.23
            || y == 32.
            || y == 23.
            || (x - 65. + h * 0.26).abs() < 1.
        {
            BLACK
        } else {
            glass(x, y, z, true)
        };
    }
    if z > width - 1. { LIGHT } else { RED }
}

fn nose(x: f32, y: f32, z: f32, top: f32) -> Option<Color> {
    if z >= 20. && (3.0..=10.0).contains(&x) && y > top - 2.4 {
        return Some(if x >= 9. {
            0xff9623
        } else if y > top - 1.3 {
            0xd5f8ff
        } else {
            CARBON
        });
    }
    let sweep = x - (z - 13.) * 0.95;
    if z >= 12. && z < 21. && y > top - 2.6 && y >= 14. && (-2.0..=4.0).contains(&sweep) {
        return Some(if z == 20.5 && sweep < 1. {
            0xff9421
        } else if sweep < -0.5 || (1.3..2.4).contains(&sweep) {
            0xe7fcff
        } else if sweep < 1. {
            0x72b5dc
        } else {
            BLACK
        });
    }
    if z >= 12. && z < 21. && y >= 13. && y > top - 3.6 && sweep < 4. {
        return Some(BLACK);
    }
    if y <= 5. {
        return Some(if y == 5. { EDGE } else { BLACK });
    }
    if y <= 12. && z < 12.5 - (y - 6.) * 0.55 {
        return Some(if y == 6. || y == 12. {
            CARBON
        } else if (z + y) % 3. < 1. {
            0x1e2330
        } else {
            BLACK
        });
    }
    if (7.0..=12.0).contains(&y) && z >= 14. - (y - 7.) * 0.42 && z < 20. {
        return Some(if y == 9. || y == 11. { EDGE } else { BLACK });
    }
    None
}

fn tail(y: f32, z: f32) -> Option<Color> {
    if y <= 10. {
        let pipe = (z - 13.5).abs() - 2.;
        let radius = pipe.hypot(y - 7.5);
        if radius < 2.1 {
            return Some(if radius < 1.2 { BLACK } else { SILVER });
        }
        return Some(if z % 4. < 1. && z < 10. {
            EDGE
        } else if y < 8. {
            BLACK
        } else {
            CARBON
        });
    }
    if (15.0..=19.0).contains(&y) && z < 22. {
        return Some(
            if y == 18. || (y == 16. && z > 10.) || (z == 19.5 && y == 17.) {
                if z < 9. { 0xdb0624 } else { 0xff8971 }
            } else {
                BLACK
            },
        );
    }

    None
}

// Blend the centerline and shoulder profiles, leaving room over each tire.
fn body_section(x: f32, y: f32, z: f32, dx: f32) -> (f32, f32) {
    let deck = profile(
        x,
        &[
            (0., 14.),
            (5., 16.),
            (19., 19.),
            (34., 22.),
            (53., 22.),
            (72., 23.),
            (94., 22.),
            (103., 21.),
            (111., 23.),
        ],
    );
    let shoulder = profile(
        x,
        &[
            (0., 14.),
            (8., 19.),
            (16., 24.),
            (23., 26.),
            (30., 25.),
            (42., 22.),
            (60., 22.),
            (72., 25.),
            (86., 27.),
            (95., 26.),
            (106., 22.),
            (111., 21.),
        ],
    );
    let blend = ((z - 9.) / 9.).clamp(0., 1.);
    let top = deck + blend * (shoulder - deck) - (z - 20.).max(0.) * 0.65;

    let top = if dx.abs() < 13. && z >= 20. && z < 24. {
        top.max(11.5 + (14.2_f32.powi(2) - dx * dx).sqrt())
    } else {
        top
    };
    let waist = ((x - 51.).abs() / 28.).min(1.);
    let width = profile(
        x,
        &[
            (0., 20.),
            (12., 24.),
            (23., 25.),
            (42., 22.),
            (59., 22.),
            (79., 25.),
            (92., 25.),
            (111., 22.),
        ],
    ) - (y - 19.).max(0.) * 0.18
        - (1. - waist) * (1. - (y - 12.).abs() / 8.).max(0.) * 1.7;
    let width = if dx.abs() < 13. { 24. } else { width };
    (top, width)
}

fn door(x: f32, y: f32) -> Option<Color> {
    let cut = 53. + (y - 7.) * 1.42;
    if x > cut && x <= 72. - (y - 14.).abs() * 0.32 && (8.0..=19.0).contains(&y) {
        return Some(if x > 68. {
            CARBON
        } else if x >= 65. && y % 3. == 0. {
            0x353c49
        } else {
            BLACK
        });
    }
    if (7.0..=22.0).contains(&y)
        && ((x - 38. - (y - 12.).abs() * 0.22).abs() < 0.55
            || (x - 64. + (17. - y).max(0.) * 0.94).abs() < 0.55
            || (y == 7. && x >= 39. && x <= 55.))
    {
        return Some(SEAM);
    }
    if y == 20. && (58.0..=62.0).contains(&x) {
        return Some(CARBON);
    }
    if (x - cut).abs() < 1. && y >= 8. && y <= 20. {
        return Some(LIGHT);
    }
    None
}

// z measures distance from the center plane, so both sides share the same model.
fn voxel(x: f32, y: f32, z: f32) -> Color {
    let dx = x - if x < 55. { 23. } else { 88. };
    let dy = y - 11.5;
    let r = dx.hypot(dy);
    if z >= 16. && r < 13.1 {
        return wheel(dx, dy, z, r);
    }
    // A thin wing with twin inboard mounts and turned-down tips.
    if x >= 104. && x <= 109. && z < 22. {
        if y == 26. || (z > 21. && y >= 24. && y <= 27.) {
            return if z > 21. {
                RED
            } else if x == 109. {
                EDGE
            } else {
                CARBON
            };
        }
        if z >= 10. && z < 12. && x >= 106. && x <= 107. && y >= 21. && y <= 25. {
            return BLACK;
        }
    }
    if y < 4. {
        return 0;
    }

    if (39.0..=44.0).contains(&x) && (25.0..=27.0).contains(&y) && z >= 21. && x + z < 69. {
        return if y == 25. {
            BLACK
        } else if x == 44. {
            SILVER
        } else if y == 27. {
            LIGHT
        } else {
            RED
        };
    }
    if (40.0..=41.0).contains(&x) && (23.0..=25.0).contains(&y) && (19.0..=22.0).contains(&z) {
        return CARBON;
    }

    let corner = (z - 12.).max(0.);
    let start = corner * corner * 0.046 + if y <= 5. { 0. } else { 1. };
    let end = 111. - corner * corner * 0.032;
    if x < start || x > end {
        return 0;
    }
    let (top, width) = body_section(x, y, z, dx);
    let arch = r < 14.4 && dy > -5.;
    if y > top || z > width {
        if y >= 22. {
            return canopy(x, y, z);
        }
        return 0;
    }
    if x < 14.
        && let Some(color) = nose(x, y, z, top)
    {
        return color;
    }
    if x > 104.
        && let Some(color) = tail(y, z)
    {
        return color;
    }
    if y <= 5. {
        return if y == 5. && z > 19. { EDGE } else { BLACK };
    }
    if arch && z > 21. {
        return if dy > 0. { LIGHT } else { 0xb20c20 };
    }

    if y > top - 1.9 && x < 32. {
        let line = z - (6. + x * 0.21);
        if (15.0..=25.0).contains(&x) && (-5.0..=-1.0).contains(&line) {
            return if x % 3. == 0. { 0x444956 } else { BLACK };
        }
        if line.abs() < 0.65 {
            return LIGHT;
        }
        if line > 0. && line < 2. {
            return 0xb8081b;
        }
    }
    if z > width - 1.6
        && (37.0..=74.0).contains(&x)
        && let Some(color) = door(x, y)
    {
        return color;
    }
    if y > top - 1. {
        return if z >= 17. && z < 21. {
            LIGHT
        } else if z < 9. {
            0xf92527
        } else {
            RED
        };
    }
    match y as i32 {
        6 => RED,
        7..=10 => 0x950b20,
        11..=14 => 0xb60920,
        15..=17 => 0xd50e20,
        18 => LIGHT,
        _ => RED,
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for y in 0..38 {
        for z in 0..52 {
            for x in 0..112 {
                let color = voxel(x as f32, y as f32, (z as f32 - 25.5).abs());
                out.write_all(&color.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
