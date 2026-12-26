use std::io::{self, Write};

type Color = u32;
const BLACK: Color = 0x0b0d16;
const CARBON: Color = 0x202431;
const STEEL: Color = 0x555f70;
const RUBY: Color = 0x990720;
const RED: Color = 0xd80c22;
const SCARLET: Color = 0xf4212a;
const GLOW: Color = 0xff5144;

// Linear interpolation between successive body stations along the chassis.
fn profile(x: f64, stations: &[(f64, f64)]) -> f64 {
    for pair in stations.windows(2) {
        let (a, u) = pair[0];
        let (b, v) = pair[1];
        if x <= b {
            return u + (v - u) * ((x - a) / (b - a)).max(0.0);
        }
    }
    stations.last().unwrap().1
}

// d is distance from the center plane, shared by both halves of the car.
fn wheel(dx: f64, y: f64, d: f64) -> Color {
    let dy = y - 10.0;
    let r = dx.hypot(dy);
    if d < 14.0 || d > 24.0 || r > 10.65 || (d > 23.0 && r > 10.1) {
        return 0;
    }
    if r > 8.25 {
        return if r < 8.85 {
            0x333541
        } else if d > 23.0 {
            0x171820
        } else if (d as i32) % 3 == 0 {
            BLACK
        } else {
            0x22232c
        };
    }
    if d < 22.0 {
        return BLACK;
    }
    if r > 7.45 {
        return if dy > 0.0 { 0xe7edf3 } else { 0x8995a8 };
    }
    if r < 1.1 {
        return RED;
    }
    if r < 2.0 {
        return STEEL;
    }
    // Five tapered spokes above a recessed brake disc.
    let angle = (dx.atan2(dy) * 5.0).cos();
    if angle > 0.62 {
        return if dx + dy > 0.0 { 0xfff8ec } else { 0x9eaabe };
    }
    if d > 23.0 {
        return 0;
    }
    if dx < -3.0 && dy.abs() < 2.0 {
        return 0xff9419;
    }
    if r < 6.4 { 0x303443 } else { BLACK }
}

fn cabin(x: f64, y: f64, d: f64) -> Color {
    let crown = profile(
        x,
        &[
            (28.0, 19.0),
            (49.0, 33.0),
            (55.0, 35.0),
            (66.0, 35.0),
            (72.0, 34.0),
            (81.0, 29.0),
            (96.0, 22.0),
        ],
    ) - 1.65 * (d / 17.0).powi(4);
    let width = 19.8 - 0.36 * (y - 21.0) - 0.005 * (x - 59.0).powi(2);
    if y > crown || d > width || !(28.0..=96.0).contains(&x) {
        return 0;
    }

    let edge = width - d;
    let front = 33.0 + 1.56 * (y - 21.0);
    let back = 82.0 - 1.06 * (y - 22.0);

    if edge < 1.55 && y < 32.5 && x > front && x < back && y > 20.0 + (x - 42.0) * 0.093 {
        return if x - front < 2.0 || back - x < 2.0 || (64.0..66.0).contains(&x) || y == 32.0 {
            BLACK
        } else if x > 66.0 || y < 24.0 {
            0x132339
        } else if x + y * 0.62 < 70.0 {
            0x386682
        } else {
            0x23425e
        };
    }
    if edge >= 1.55 && x < 51.0 - 0.013 * d * d && x > 28.0 + 0.012 * d * d {
        return if edge < 2.5 || x > 49.0 - 0.013 * d * d {
            BLACK
        } else if x + d * 0.46 > 47.0 {
            0x5485a1
        } else if x > 37.0 {
            0x345975
        } else {
            0x203951
        };
    }
    if x > 72.0 && d < 12.5 && x < 93.0 {
        return if x as i32 % 4 == 0 {
            CARBON
        } else if d > 11.0 {
            BLACK
        } else {
            0x16283c
        };
    }
    if edge < 0.8 {
        RED
    } else if edge < 2.0 {
        GLOW
    } else {
        SCARLET
    }
}

fn nose(x: f64, y: f64, d: f64, top: f64) -> Option<Color> {
    // Swept lamps with a pair of white running lights.
    let sweep = x - 0.64 * (d - 13.0);
    if (12.0..21.0).contains(&d) && (2.0..9.0).contains(&sweep) && y >= top - 1.6 {
        return Some(if sweep < 3.6 || (d > 18.0 && sweep < 8.0) {
            0xeaffff
        } else if sweep < 5.0 {
            0x76bada
        } else if d < 13.0 || sweep > 8.0 {
            BLACK
        } else {
            0x233141
        });
    }
    if x < 9.0 && (6.0..=11.0).contains(&y) {
        if d < 12.0 - 0.48 * (y - 6.0) {
            return Some(if y == 11.0 || y == 7.0 || d < 1.0 {
                CARBON
            } else {
                BLACK
            });
        }
        if d >= 14.0 - 0.38 * (y - 6.0) && d < 20.0 {
            return Some(if y == 8.0 || y == 10.0 {
                0x333946
            } else {
                BLACK
            });
        }
    }
    if (15.0..27.0).contains(&x) && (6.0..9.0).contains(&d) && y > top - 1.2 {
        return Some(if x as i32 % 3 == 0 { RUBY } else { CARBON });
    }
    None
}

fn tail(x: f64, y: f64, d: f64) -> Option<Color> {
    if x < 104.0 {
        return None;
    }
    if (13.0..=19.0).contains(&y) && d < 21.0 {
        let r = (d - if d < 13.0 { 9.5 } else { 16.5 }).hypot(y - 16.0);
        return Some(if r < 1.5 {
            0x670417
        } else if r < 2.4 {
            0xff7954
        } else if r < 3.0 {
            0xff2325
        } else if r < 3.25 {
            0xf01119
        } else {
            BLACK
        });
    }
    if y <= 9.0 {
        let r = (d - if d < 15.0 { 12.5 } else { 17.5 }).hypot(y - 7.0);
        return Some(if r < 1.5 {
            BLACK
        } else if r < 2.3 {
            0xdee6ec
        } else if d < 10.0 && d as i32 % 4 == 1 {
            STEEL
        } else {
            CARBON
        });
    }
    None
}

fn voxel(x: f64, y: f64, d: f64) -> Color {
    let dx = x - if x < 55.0 { 22.0 } else { 88.0 };
    let arch = dx.hypot((y - 10.0).max(0.0));
    if d > 13.0 && arch < 11.3 {
        return wheel(dx, y, d);
    }

    // Mirror stalks and painted shells.
    if (39.0..=43.0).contains(&x) && (21.0..=25.0).contains(&d) && (24.0..=26.0).contains(&y) {
        return if x == 43.0 {
            0x7994aa
        } else if y == 24.0 {
            BLACK
        } else {
            SCARLET
        };
    }
    if (40.0..=41.0).contains(&x) && (17.0..22.0).contains(&d) && (22.0..=24.0).contains(&y) {
        return CARBON;
    }

    let width = profile(
        x,
        &[
            (0.0, 13.0),
            (3.0, 19.0),
            (9.0, 23.0),
            (20.0, 25.0),
            (28.0, 25.0),
            (39.0, 22.0),
            (58.0, 21.5),
            (72.0, 24.0),
            (83.0, 25.0),
            (97.0, 25.0),
            (107.0, 23.0),
            (110.0, 21.0),
            (111.0, 20.0),
        ],
    );
    let center = profile(
        x,
        &[
            (0.0, 12.0),
            (5.0, 15.0),
            (17.0, 18.0),
            (31.0, 20.0),
            (54.0, 20.0),
            (70.0, 21.0),
            (92.0, 22.0),
            (107.0, 22.0),
            (111.0, 23.0),
        ],
    );
    let shoulder = profile(
        x,
        &[
            (0.0, 12.0),
            (7.0, 17.0),
            (15.0, 21.0),
            (21.0, 23.0),
            (26.0, 23.0),
            (37.0, 20.0),
            (51.0, 20.0),
            (68.0, 22.0),
            (82.0, 24.0),
            (91.0, 24.0),
            (103.0, 22.0),
            (111.0, 23.0),
        ],
    );
    // Blend the hood and deck into the shoulders, keeping clearance over each tire.
    let ridge = ((d - 8.0) / 10.0).clamp(0.0, 1.0);
    let top = center + ridge * (shoulder - center) - (d - width + 4.0).max(0.0).powi(2) * 0.18;
    let top = top.max(23.3 - dx * dx * 0.06 - (d - 19.0).abs() * 0.58);
    if x >= 108.0 && y == 23.0 && d < 21.0 {
        return if x == 108.0 { RED } else { CARBON };
    }
    if y > top {
        return cabin(x, y, d);
    }
    if x <= 10.0 && y == 4.0 && d < (width + 3.0).min(24.0) {
        return 0x343744;
    }
    if x == 0.0 && y > 4.0 {
        return 0;
    }
    if y < 4.0 || d > width {
        return 0;
    }
    if y <= 5.0 && x < 104.0 {
        return if y == 5.0 && x > 33.0 && x < 77.0 {
            RED
        } else {
            CARBON
        };
    }
    let edge = width - d;
    if arch < 12.6 && edge < 2.0 {
        return if arch < 12.0 { RUBY } else { SCARLET };
    }
    if x > 96.0 && x < 103.0 && d < 6.0 && y >= 22.0 {
        return if x as i32 % 2 == 0 { RUBY } else { CARBON };
    }
    if x < 30.0
        && let Some(color) = nose(x, y, d, top)
    {
        return color;
    }
    if let Some(color) = tail(x, y, d) {
        return color;
    }
    // Undercut the doors above the sill.
    if edge < 2.0 && (38.0..72.0).contains(&x) && y < 12.0 && y > 6.0 && edge < (12.0 - y) * 0.23 {
        return 0;
    }
    if edge < 3.0 {
        let seam = 67.0 - (17.0 - y).max(0.0) * 0.54;
        if x >= seam + 2.0
            && x < 76.0
            && y > 7.0 + (x - 66.0) * 0.36
            && y < 19.0 - (75.0 - x) * 0.45
        {
            return if x < seam + 4.0 {
                RUBY
            } else if x < 73.0 {
                CARBON
            } else {
                BLACK
            };
        }
        if y == 18.0 && (59.0..64.0).contains(&x) {
            return BLACK;
        }
        if (8.0..=20.0).contains(&y)
            && (x == 36.0 || (x - seam).abs() < 0.5 || (y == 8.0 && x > 36.0 && x < seam))
        {
            return 0x590c1d;
        }
        if (35.0..43.0).contains(&x) && (14.0..=16.0).contains(&y) && x < 41.0 + (y - 14.0) {
            return CARBON;
        }
        if y < 8.0 {
            return RUBY;
        }
        if y < top - 5.0 {
            return 0xb40821;
        }
        if y < top - 4.0 {
            return GLOW;
        }
        return RED;
    }
    if x < 32.0 {
        let line = d - 7.0 - x * 0.17;
        if line.abs() < 0.65 {
            return 0xbc091d;
        }
        if line > 0.65 && line < 2.0 {
            return GLOW;
        }
    }
    if x > 107.0 && y > 21.0 {
        return GLOW;
    }
    if edge < 4.0 {
        GLOW
    } else if ridge > 0.4 {
        0xe61924
    } else {
        SCARLET
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for y in 0..38 {
        for z in 0..52 {
            let d = (z as f64 - 25.5).abs();
            for x in 0..112 {
                out.write_all(&voxel(x as f64, y as f64, d).to_le_bytes())?;
            }
        }
    }
    out.flush()
}
