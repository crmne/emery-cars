use std::f64::consts::TAU;
use std::io::{self, Write};

type Color = u32;
const INK: Color = 0x0b0e16;
const CARBON: Color = 0x202431;
const EDGE: Color = 0x414758;
const SEAM: Color = 0x650e21;
const RED: Color = 0xe51626;
const SCARLET: Color = 0xff3034;
const LIGHT: Color = 0xe4ffff;

fn profile(t: f64, points: &[(f64, f64)]) -> f64 {
    for w in points.windows(2) {
        let (a, u) = w[0];
        let (b, v) = w[1];
        if t <= b {
            return u + (v - u) * ((t - a) / (b - a)).max(0.0);
        }
    }
    points.last().unwrap().1
}

// Radial section through a wheel, from the ventilated rotor to the rim lip.
fn wheel(dx: f64, dy: f64, s: f64) -> Color {
    let r = dx.hypot(dy);
    if s < 16.0 {
        return if r <= 3.0 { CARBON } else { 0 };
    }
    if r > 11.55 || (s > 24.0 && r > 10.95) {
        return 0;
    }
    let angle = dy.atan2(dx);
    if r > 8.6 {
        return if s > 24.0 {
            if r < 9.6 { 0x292c37 } else { 0x181a24 }
        } else if s == 19.5 || s == 22.5 || (angle * 32.0).sin() > 0.65 {
            0x11131b
        } else {
            0x22242d
        };
    }
    if s < 23.0 {
        return INK;
    }
    if r > 7.65 {
        return if dy > 1.0 { 0xf5f8ff } else { 0xa8b5c6 };
    }
    if r < 2.2 {
        return if r < 1.0 { 0xffb526 } else { 0x505668 };
    }
    // Fold the angle into five sectors, then fork each spoke toward the rim.
    let phase = (angle / TAU * 5.0 + 0.5).rem_euclid(1.0) - 0.5;
    let spoke = (phase.abs() * r * TAU / 5.0 - (r - 3.0).max(0.0) * 0.36).abs();
    if spoke < 0.62 {
        return if phase > 0.0 { 0xf1f3fc } else { 0x8391a7 };
    }
    if s > 24.0 {
        return 0;
    }
    if dx >= 3.0 && dy.abs() <= 3.0 {
        return 0xff4123;
    }
    if r < 6.6 && (angle * 19.0).cos() < 0.6 {
        0x454954
    } else {
        INK
    }
}

fn glass(y: f64, streak: f64) -> Color {
    if (29.0..30.3).contains(&streak) || (50.0..51.5).contains(&streak) {
        0x6689a3
    } else if y >= 32.0 {
        0x456980
    } else if y >= 29.0 {
        0x304f68
    } else if y >= 26.0 {
        0x21394f
    } else {
        0x142436
    }
}

fn cabin(x: f64, y: f64, s: f64) -> Color {
    if y < 20.0 {
        return 0;
    }
    let front = 30.0 + 1.28 * (y - 21.0) + 0.013 * s * s;
    let back = 96.0 - 1.94 * (y - 21.0) - 0.014 * s * s;
    let side = 20.8 - 0.39 * (y - 21.0) - 0.003 * (x - 57.0).powi(2);
    if x < front || x > back || s > side || y > 36.0 - 0.006 * s * s - 0.007 * (x - 58.0).powi(2) {
        return 0;
    }
    let belt = 21.0 + (x - 55.0).max(0.0) * 0.16;
    if y < belt {
        return RED;
    }
    if y >= 34.0 && x > front + 0.9 && x < back - 1.0 {
        return SCARLET;
    }
    if x < front + 1.6 && s < side - 1.0 {
        if s > side - 2.0 || y <= 21.0 || y >= 35.0 {
            return INK;
        }
        return glass(y, s + y * 0.6);
    }
    if x > back - 2.1 && s < 13.0 {
        if s > 11.0 || y >= 34.0 || y < 24.0 {
            return CARBON;
        }
        if x as i32 % 4 == 0 {
            return EDGE;
        }
        return INK;
    }
    let tip = 80.0 - 1.47 * (y - 24.0);
    if x >= front + 1.5 && x <= tip && y <= 33.0 {
        if y < belt + 1.0
            || y >= 33.0
            || x < front + 3.0
            || x >= tip - 1.5
            || (64.0..=65.0).contains(&x)
        {
            return INK;
        }
        return glass(y, x + s * 0.52 - y * 0.35);
    }
    if s > side - 1.0 { RED } else { SCARLET }
}

fn nose(y: f64, s: f64, depth: f64) -> Color {
    if y <= 5.0 {
        return if y == 5.0 { EDGE } else { INK };
    }
    if y <= 12.0 && s < 13.5 - (y - 6.0) * 0.62 {
        if depth < 1.0 {
            return 0;
        }
        if y == 6.0 || s > 12.0 - (y - 6.0) * 0.62 {
            return CARBON;
        }
        return if (s as i32 + y as i32) % 3 == 0 {
            0x1c202c
        } else {
            INK
        };
    }
    if y <= 13.0 && s >= 16.0 - (y - 6.0) * 0.45 && s <= 21.0 {
        if depth < 1.0 {
            return 0;
        }
        return if y == 8.0 || y == 11.0 { EDGE } else { INK };
    }
    if y == 6.0 || y == 13.0 { 0xb20c20 } else { RED }
}

fn tail(x: f64, y: f64, s: f64) -> Color {
    if y <= 10.0 - 0.025 * s * s || (y <= 10.0 && (12.0..18.0).contains(&s)) {
        return if s as i32 % 4 == 1 && y < 9.0 {
            EDGE
        } else {
            INK
        };
    }
    if (15.0..=19.0).contains(&y) && s < 22.0 {
        if y == 18.0 || (s > 11.0 && (y == 16.0 || (y == 17.0 && (s > 20.0 || s < 13.0)))) {
            return if y == 18.0 && s > 8.0 {
                0xffa06a
            } else {
                0xff0928
            };
        }
        return INK;
    }
    if y >= 22.0 && x >= 108.0 {
        return CARBON;
    }
    if y < 13.0 { 0x9e0a21 } else { RED }
}

// s measures distance from the longitudinal centre plane, in half-offset cells.
fn voxel(x: f64, y: f64, s: f64) -> Color {
    let dx = x - if x < 56.0 { 23.0 } else { 89.0 };
    // The wheel wells have straight sides below the axle.
    let radius = dx.hypot((y - 11.0).max(0.0));
    if s > 15.0 && radius < 12.65 {
        return wheel(dx, y - 11.0, s);
    }
    if let Some(color) = trim(x, y, s) {
        return color;
    }
    let width = profile(
        x,
        &[
            (0.0, 15.0),
            (4.0, 21.0),
            (11.0, 23.5),
            (21.0, 24.6),
            (30.0, 24.0),
            (40.0, 22.5),
            (59.0, 22.0),
            (69.0, 23.0),
            (80.0, 25.0),
            (94.0, 25.0),
            (105.0, 24.0),
            (111.0, 19.0),
        ],
    );
    let waist = profile(
        y,
        &[
            (4.0, 1.0),
            (6.0, 0.4),
            (10.0, 1.4),
            (17.0, 0.0),
            (21.0, 0.3),
            (25.0, 2.0),
        ],
    );
    let arch = s > 20.0 && radius < 13.7;
    let edge = if arch { width + 0.5 } else { width - waist };
    let start = 0.009 * s * s
        + if y <= 5.0 {
            -0.8
        } else {
            1.0 + (y - 13.0).max(0.0) * 0.42
        };
    let end = 111.0 - 0.006 * s * s - (13.0 - y).max(0.0) * 0.25;
    if y < 4.0 || x < start || x > end {
        return 0;
    }
    // Blend the centreline profile into the two raised fender crowns.
    let deck = profile(
        x,
        &[
            (0.0, 13.0),
            (5.0, 16.0),
            (15.0, 18.0),
            (31.0, 21.0),
            (54.0, 21.0),
            (78.0, 23.0),
            (94.0, 22.0),
            (104.0, 21.0),
            (110.0, 23.0),
        ],
    );
    let crown = profile(
        x,
        &[
            (0.0, 14.0),
            (7.0, 19.0),
            (15.0, 23.0),
            (22.0, 25.0),
            (28.0, 24.0),
            (36.0, 21.0),
            (56.0, 21.0),
            (70.0, 23.0),
            (82.0, 25.0),
            (92.0, 25.0),
            (105.0, 22.0),
            (111.0, 22.0),
        ],
    );
    let blend = ((s - 9.0) / 10.0).clamp(0.0, 1.0);
    let top = deck + blend * (crown - deck) - (s - 20.0).max(0.0) * 0.52;
    if y > top || s > edge {
        return cabin(x, y, s);
    }
    if arch && s >= edge - 1.0 {
        return if y > 18.0 {
            SCARLET
        } else if y <= 5.0 {
            CARBON
        } else {
            0xc20c20
        };
    }
    if (8.0..=10.0).contains(&x) && y == 15.0 && s > 21.0 {
        return 0xff9a26;
    }
    if x < 15.0 && s >= 11.0 && s <= 21.0 && y >= top - 2.2 {
        let sweep = x - 3.0 - (s - 11.0) * 0.62;
        if sweep >= 0.0 && sweep <= 4.5 {
            if sweep < 1.45 || (s >= 19.0 && sweep < 4.0) {
                return LIGHT;
            }
            if sweep >= 2.0 && sweep < 3.1 && s < 18.0 {
                return 0x87ceeb;
            }
            return INK;
        }
    }
    if x < 8.0 && y < top - 1.0 {
        return nose(y, s, x - start);
    }
    if x >= 104.0 && (x >= end - 3.0 || y <= 10.0) {
        return tail(x, y, s);
    }
    if y > top - 1.0 {
        if (14.0..=25.0).contains(&x)
            && s >= 5.0 + 0.34 * (x - 14.0)
            && s <= 9.0 + 0.17 * (x - 14.0)
        {
            return if x as i32 % 3 == 0 { EDGE } else { INK };
        }
        if x < 32.0 && (s - 6.0 - x * 0.27).abs() < 0.6 {
            return 0xff6560;
        }
        return if s > 21.0 {
            RED
        } else if s >= 18.0 {
            0xff5148
        } else {
            SCARLET
        };
    }
    if y <= 5.0 {
        return if y == 5.0 { CARBON } else { INK };
    }
    if y > top - 2.0 && s < 19.0 {
        return SCARLET;
    }
    flank(x, y, s, edge)
}

fn trim(x: f64, y: f64, s: f64) -> Option<Color> {
    if (38.0..=40.0).contains(&x) && y == 21.0 && (18.0..22.0).contains(&s) {
        return Some(CARBON);
    }
    if (38.0..=42.0).contains(&x) && (22.0..=24.0).contains(&y) && s >= 19.0 {
        if s <= 22.0 {
            return Some(if y == 22.0 && x <= 40.0 { INK } else { 0 });
        }
        if x == 38.0 && (s > 24.0 || y == 24.0) {
            return Some(0);
        }
        if x == 42.0 && y == 23.0 {
            return Some(0x8db0c0);
        }
        return Some(if y == 22.0 { CARBON } else { SCARLET });
    }

    if x >= 106.0 && x <= 110.0 {
        let pipe = (s - 15.5).hypot(y - 8.0);
        if pipe <= 2.3 {
            return Some(if pipe < 1.4 {
                INK
            } else if y > 8.0 {
                0xf5f2e7
            } else {
                0x8995ab
            });
        }
    }
    // Rear aerofoil and its swept supports.
    if (104.0..=110.0).contains(&x) && s < 22.0 && y == 27.0 {
        return Some(if x == 104.0 { EDGE } else { CARBON });
    }
    if (103.0..=110.0).contains(&x) && s == 21.5 && (25.0..=28.0).contains(&y) {
        return Some(if y == 28.0 { RED } else { INK });
    }
    if (22.0..=26.0).contains(&y)
        && (9.0..11.0).contains(&s)
        && (x - 103.0 - (y - 22.0) * 0.6).abs() <= 1.5
    {
        return Some(INK);
    }
    None
}

fn flank(x: f64, y: f64, s: f64, edge: f64) -> Color {
    if s > edge - 3.0 && (36.0..=76.0).contains(&x) {
        let scoop = 56.0 + (y - 7.0) * 0.95;
        let lip = (60.0 + (y - 7.0) * 1.65).min(73.0);
        if y >= 7.0 && y <= 18.0 && x >= scoop && x <= lip + 2.0 {
            if x > lip {
                return if y < 15.0 { RED } else { 0xc20c20 };
            }
            if x < scoop + 1.2 || y == 18.0 {
                return SEAM;
            }
            return if x >= lip - 1.5 { EDGE } else { INK };
        }
        if (x == 39.0 && y >= 8.0)
            || (y == 8.0 && (39.0..=57.0).contains(&x))
            || (x == 66.0 && y >= 18.0)
        {
            return SEAM;
        }
        if y == 18.0 && (58.0..=62.0).contains(&x) {
            return CARBON;
        }
    }
    match y as i32 {
        6 => RED,
        7..=10 => 0x990c20,
        11..=14 => 0xc60e22,
        19 => SCARLET,
        _ => RED,
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for y in 0..38 {
        for z in 0..52 {
            let s = (z as f64 - 25.5).abs();
            for x in 0..112 {
                out.write_all(&voxel(x as f64, y as f64, s).to_le_bytes())?;
            }
        }
    }
    out.flush()
}
