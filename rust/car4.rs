use std::io::{self, Write};

type Color = u32;
const CARBON: Color = 0x171b24;
const MESH: Color = 0x090d14;
const EDGE: Color = 0x393f4a;
const SEAM: Color = 0x690e1a;
const RED: Color = 0xe51621;
const FLARE: Color = 0xff3830;
const LED: Color = 0xe7fbff;

// Linear sections through the design stations along an axis.
fn profile(t: f64, stations: &[(f64, f64)]) -> f64 {
    for pair in stations.windows(2) {
        let (a, u) = pair[0];
        let (b, v) = pair[1];
        if t <= b {
            return u + (v - u) * ((t - a) / (b - a)).max(0.0);
        }
    }
    stations.last().unwrap().1
}

// d is distance from the longitudinal plane of symmetry.
fn wheel(dx: f64, y: f64, d: f64) -> Color {
    let h = y - 11.0;
    let r = dx.hypot(h);
    if !(13.0..=23.5).contains(&d) || r > 11.55 || (r > 10.85 && (d < 14.0 || d > 23.0)) {
        return 0;
    }
    if r > 8.6 {
        return if r > 10.85 {
            0x151720
        } else if d > 23.0 {
            if r > 10.0 { 0x292d36 } else { 0x1d2029 }
        } else if [16.5, 19.5, 21.5].contains(&d) {
            MESH
        } else {
            0x23252c
        };
    }

    let gold = if h > 2.0 {
        0xffda90
    } else if h > -4.0 {
        0xe5a44b
    } else {
        0xb97532
    };
    if r > 7.65 {
        return if d > 23.0 { gold } else { CARBON };
    }
    if r < 1.5 {
        return if r == 0.0 { 0xffdc92 } else { CARBON };
    }
    // Fork each of the five spokes as it approaches the rim.
    let angle = dx.atan2(h) * 5.0;
    let offset = angle.sin().atan2(angle.cos()).abs() * r / 5.0;
    if d > 23.0 && ((offset - (r - 4.0).max(0.0) * 0.46).abs() < 0.62 || r < 2.3) {
        return gold;
    }
    if d > 23.0 {
        return 0;
    }
    if dx > 4.0 && h.abs() <= 2.0 {
        return 0xff3020;
    }
    if r < 6.6 {
        if (dx + 2.0 * h) % 3.0 == 0.0 {
            0x161923
        } else {
            0x373a44
        }
    } else {
        MESH
    }
}

fn canopy(x: f64, y: f64, d: f64) -> Color {
    let crown = profile(
        x,
        &[
            (29.0, 19.0),
            (35.0, 23.0),
            (48.0, 32.0),
            (54.0, 35.0),
            (60.0, 36.0),
            (69.0, 35.0),
            (74.0, 33.0),
            (90.0, 24.0),
        ],
    );
    let width = profile(y, &[(20.0, 19.0), (25.0, 18.0), (31.0, 16.0), (36.0, 13.0)]);
    if !(29.0..=90.0).contains(&x) || d > width || y > crown - 0.012 * d * d {
        return 0;
    }
    let side = d > width - 1.25;
    let glass = if y >= 32.0 {
        0x517693
    } else if y >= 29.0 {
        0x345570
    } else if y >= 25.0 {
        0x223b54
    } else {
        0x14283c
    };
    if side {
        let leading = 35.0 + 1.47 * (y - 22.0);
        let trailing = 81.0 - 1.25 * (y - 22.0);
        if x < leading || x > trailing || y >= 33.0 {
            return RED;
        }
        if x < leading + 1.6 || x > trailing - 1.6 || y == 32.0 || (x - 66.0).abs() < 1.1 {
            return CARBON;
        }
        return match x + y * 1.5 {
            90.0..=93.0 => 0x426580,
            94.0..=95.0 => 0x345570,
            t if t > 95.0 => 0x16283a,
            _ => glass,
        };
    }
    if x < 53.0 - 0.016 * d * d {
        if d > width - 2.6 {
            return FLARE;
        }
        if d > width - 3.5 || x > 51.0 - 0.016 * d * d {
            return CARBON;
        }
        return glass;
    }
    if x >= 70.0 + 0.022 * d * d && d < 12.0 {
        if x >= 76.0 && x % 4.0 < 2.0 {
            return CARBON;
        }
        return if d > 10.0 || x < 72.0 { MESH } else { 0x203347 };
    }
    if d > width - 2.0 { FLARE } else { RED }
}

fn nose(x: f64, y: f64, d: f64, front: f64, top: f64) -> Option<Color> {
    let depth = x - front;
    if y <= 5.0 {
        return Some(if y == 4.0 { EDGE } else { CARBON });
    }
    if depth < 4.0 && y <= 11.0 {
        if d < 12.0 - (y - 6.0) * 0.65 {
            return Some(if d == 6.5 || y == 6.0 { EDGE } else { MESH });
        }
        if d > 13.0 - (y - 6.0) * 0.42 && d < 20.0 {
            return Some(if y == 8.0 || y == 10.0 {
                0x303540
            } else {
                MESH
            });
        }
    }
    // Swept lamps wrap from the bumper over the fender.
    let start = 2.0 + (d - 11.0) * 0.37;
    if (11.0..=20.0).contains(&d)
        && x >= start
        && x < start + 2.0 + (d - 11.0) * 0.64
        && y >= top.floor() - 2.0
    {
        return Some(
            if x < start + 1.3 || d > 19.0 || x < start + 3.0 && d < 13.0 {
                LED
            } else if y < top.floor() {
                0x304259
            } else if x < start + 4.0 && x >= start + 2.0 && d > 14.0 {
                0xa8dfff
            } else {
                CARBON
            },
        );
    }
    None
}

fn tail(x: f64, y: f64, d: f64, end: f64) -> Option<Color> {
    if x < end - 4.0 {
        return None;
    }
    if y <= 10.0 {
        let pipe = (d - 15.0).hypot(y - 8.0);
        return Some(if pipe < 1.3 {
            MESH
        } else if pipe < 2.2 {
            0xbac1c8
        } else if d < 11.0 && d % 4.0 < 1.0 {
            EDGE
        } else {
            CARBON
        });
    }
    if (16.0..=20.0).contains(&y) && d < 21.0 {
        return Some(
            if y == 19.0 || (y == 17.0 && d > 10.0) || (d > 19.0 && y == 18.0) {
                if d > 10.0 { 0xff9175 } else { 0xff3032 }
            } else if y == 18.0 && d > 10.0 {
                0x850723
            } else {
                MESH
            },
        );
    }
    if y <= 14.0 && d < 18.0 {
        return Some(if y == 12.0 { CARBON } else { MESH });
    }
    None
}

fn flank(x: f64, y: f64, radius: f64, shoulder: f64) -> Color {
    if radius < 13.75 {
        return if y > 16.0 { FLARE } else { 0xb10c1a };
    }
    if (36.0..=41.0).contains(&x) && (14.0..=18.0).contains(&y) && x + y * 0.5 < 48.0 {
        return if y == 16.0 { EDGE } else { MESH };
    }
    if (36.0..=74.0).contains(&x) {
        let scoop = 73.0 - (19.0 - y) * 0.53;
        if (9.0..=19.0).contains(&y) && x <= scoop && x > scoop - (y - 8.0) * 0.83 {
            return if x > scoop - 1.3 { EDGE } else { MESH };
        }
        if y >= 8.0 && (x == 41.0 || (x - (64.0 - (y - 9.0) * 0.32)).abs() < 0.55)
            || y == 8.0 && (41.0..=64.0).contains(&x)
        {
            return SEAM;
        }
        if y == 18.0 && (55.0..=59.0).contains(&x) {
            return 0x7d101c;
        }
        if (y - 7.0 - (x - 37.0) * 0.22).abs() < 0.65 {
            return FLARE;
        }
    }
    if y == (shoulder - 3.0).floor() {
        return FLARE;
    }
    if y < 10.0 {
        0x980b1b
    } else if y < 15.0 {
        0xc60d1e
    } else {
        RED
    }
}

fn car(x: f64, y: f64, d: f64) -> Color {
    let dx = x - if x < 55.0 { 23.0 } else { 87.0 };
    let radius = dx.hypot(y - 11.0);

    if d >= 13.0 && radius < 12.65 {
        return wheel(dx, y, d);
    }
    if y < 4.0 {
        return 0;
    }

    if y >= 21.0 {
        if (37.0..=42.0).contains(&x) && (18.0..=23.0).contains(&d) && y == 24.0 {
            return CARBON;
        }
        if (38.0..=43.0).contains(&x)
            && d >= 21.0
            && (24.0..=26.0).contains(&y)
            && (x - 41.0).abs() + d < 28.0
        {
            return if y == 24.0 {
                CARBON
            } else if x == 43.0 {
                0x7897ad
            } else {
                FLARE
            };
        }
        let roof = canopy(x, y, d);
        if roof != 0 && (y >= 23.0 || d < 16.0 || x > 34.0 && x < 66.0) {
            return roof;
        }
    }

    let front = (d / 9.0).powi(3) * 0.55 + if y <= 5.0 { 0.0 } else { 1.0 };
    let end = 111.0 - (d / 11.0).powi(3) * 0.65;
    let beam = profile(
        x,
        &[
            (0.0, 19.0),
            (10.0, 23.7),
            (23.0, 24.3),
            (36.0, 23.6),
            (40.0, 22.0),
            (53.0, 21.5),
            (74.0, 23.8),
            (86.0, 24.8),
            (100.0, 24.0),
            (111.0, 21.0),
        ],
    );
    let tuck = if dx.abs() < 12.0 {
        0.0
    } else {
        profile(
            y,
            &[
                (5.0, 0.0),
                (8.0, 1.5),
                (17.0, 0.0),
                (21.0, 0.0),
                (25.0, 2.0),
            ],
        )
    };
    if x < front || x > end || d > beam - tuck {
        return 0;
    }

    let deck = profile(
        x,
        &[
            (0.0, 13.0),
            (9.0, 16.0),
            (31.0, 21.0),
            (48.0, 22.0),
            (65.0, 22.0),
            (84.0, 24.0),
            (103.0, 23.0),
            (111.0, 25.0),
        ],
    );
    let shoulder = profile(
        x,
        &[
            (0.0, 14.0),
            (10.0, 20.0),
            (18.0, 24.0),
            (24.0, 25.0),
            (36.0, 22.0),
            (56.0, 21.0),
            (69.0, 23.0),
            (82.0, 26.0),
            (91.0, 26.0),
            (104.0, 23.0),
            (111.0, 25.0),
        ],
    );
    // Blend the low hood into the fenders, keeping a continuous arch
    // above the tire even where the sheet metal turns down at the sides.
    let ridge = profile(x, &[(0.0, 9.0), (23.0, 10.5), (35.0, 14.0)]);
    let top = deck + (shoulder - deck) * ((d - ridge + 3.0) / 6.0).clamp(0.0, 1.0)
        - (d - beam + 2.0).max(0.0) * 0.65;
    let arch = if d >= 12.5 && dx.abs() < 13.0 {
        11.0 + (13.0_f64.powi(2) - dx * dx).sqrt()
    } else {
        0.0
    };
    let top = top.max(arch);
    if y > top {
        return 0;
    }
    if x >= end - 2.0 && y >= 24.0 && d < 20.0 {
        return if x > end - 1.0 { EDGE } else { CARBON };
    }
    if (92.0..=101.0).contains(&x) && (6.0..13.0).contains(&d) && y == top.floor() && x % 3.0 != 0.0
    {
        return CARBON;
    }
    if x < 16.0
        && let Some(c) = nose(x, y, d, front, top)
    {
        return c;
    }
    if let Some(c) = tail(x, y, d, end) {
        return c;
    }
    if y <= 5.0 {
        return if y == 5.0 && d > beam - 2.0 {
            EDGE
        } else {
            CARBON
        };
    }

    if d > beam - tuck - 1.3 {
        return flank(x, y, radius, shoulder);
    }
    if x < 33.0 && y == top.floor() {
        if (14.0..=26.0).contains(&x) && (d - 6.5 - (x - 17.0) * 0.17).abs() < 2.3 {
            return if x % 4.0 == 0.0 { EDGE } else { CARBON };
        }
        if (d - ridge).abs() < 0.6 {
            return FLARE;
        }
        if (d - ridge + 1.0).abs() < 0.5 {
            return 0xb20c19;
        }
    }
    if d > beam - 5.0 {
        FLARE
    } else if y == top.floor() && d < ridge - 3.0 {
        0xf21c23
    } else {
        RED
    }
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
