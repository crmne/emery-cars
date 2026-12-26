use std::io::Write;

pub const CARBON: i32 = 0x171923;

pub const RUBBER: i32 = 0x10111a;

pub const VENT: i32 = 0x080c16;

pub const TRIM: i32 = 0x323845;

pub const SCARLET: i32 = 0xef202a;

pub const CHERRY: i32 = 0xbd0f23;

pub const WINE: i32 = 0x750d20;

pub const GLINT: i32 = 0xff5142;

pub fn wheel(dx: i32, y: i32, d: i32) -> i32 {
    let dy = (y as f64) - 10.5;
    let radius = (dx as f64).hypot(dy);
    if radius <= 3.0 && d == 14 {
        return TRIM;
    }
    if radius > 11.0 || d < 15 {
        return 0;
    }
    if radius > 8.5 || d < 22 {
        if d == 24 && radius > 10.6 {
            return 0;
        }
        if radius < 9.3 {
            return TRIM;
        }
        if d == 16 || d == 21 {
            return RUBBER;
        }
        return if y > 13 {
            0x292a34
        } else {
            CARBON
        };
    }
    if radius > 7.45 {
        return if y > 9 {
            0xffffee
        } else {
            0xd8b983
        };
    }
    if radius < 1.3 {
        return 0xebb452;
    }
    if radius < 2.2 {
        return VENT;
    }
    let spoke = (5.0 * (dx as f64).atan2(dy) - radius * 0.085).cos();
    if spoke > 0.68 {
        return if y > 9 {
            0xffdf96
        } else {
            0xffb84f
        };
    }
    if d == 24 {
        return 0;
    }
    if spoke > 0.08 {
        return 0xb16b31;
    }
    if dx > 3 && radius < 6.6 {
        return SCARLET;
    }
    if radius > 6.4 {
        return VENT;
    }
    return if (dx + y) % 3 == 0 {
        TRIM
    } else {
        0x242737
    };
}

pub fn deck(x: i32) -> i32 {
    match x {
        0..=5 => {
            13 + x / 2
        }
        6..=28 => {
            16 + (x - 6) / 5
        }
        29..=64 => {
            21
        }
        65..=85 => {
            21 + (x - 65) / 5
        }
        _ => {
            25 - (x - 85) / 9
        }
    }
}

pub fn width(x: i32) -> i32 {
    match x {
        0..=12 => {
            24 - ((13 - x)).pow(2) / 22
        }
        13..=32 => {
            24
        }
        33..=71 => {
            22 + (x - 52).abs() / 9
        }
        72..=97 => {
            24
        }
        _ => {
            24 - ((x - 97)).pow(2) / 34
        }
    }
}

pub fn glass(x: i32, y: i32, d: i32) -> i32 {
    let streak = x + d - y;
    if ((20)..=(21)).contains(&(streak)) || streak == 24 {
        return 0x527996;
    }
    if ((22)..=(26)).contains(&(streak)) {
        return 0x365770;
    }
    if y >= 31 {
        return 0x263e59;
    }
    if y >= 26 {
        return 0x162940;
    }
    0x101b30
}

pub fn canopy(x: i32, y: i32, d: i32) -> i32 {
    let rise = y - 21;
    let front = 28 + rise * 17 / 10 + d * d / 85;
    let back = 96 - rise * 7 / 4 - d * d / 55;
    let edge = 20 - rise / 3 - (x - 60).abs() / 12;
    if !(((front)..=(back)).contains(&(x)) && d <= edge) {
        return 0;
    }
    if y >= 36 {
        if y == 37 && (d > 12 || !((56)..=(67)).contains(&(x))) {
            return 0;
        }
        return if d >= 13 {
            GLINT
        } else {
            SCARLET
        };
    }
    if d >= edge - 1 {
        let pillar = 79 - rise;
        if x >= pillar + 2 {
            return CHERRY;
        }
        if x <= front + 1 || y == 35 {
            return SCARLET;
        }
        if x == front + 2 || x >= pillar || y == 22 || y == 34 {
            return CARBON;
        }
        if ((65)..=(66)).contains(&(x)) {
            return RUBBER;
        }
        if ((80)..=(82)).contains(&((x + y))) {
            return 0x426486;
        }
        if ((83)..=(87)).contains(&((x + y))) {
            return 0x335675;
        }
        return glass(x, y, d);
    }
    if d == edge - 2 {
        return SCARLET;
    }
    if d == edge - 3 || y == 35 {
        return CARBON;
    }
    if x >= 74 && x % 4 <= 1 {
        return CARBON;
    }
    glass(x, y, d)
}

pub fn nose(x: i32, y: i32, d: i32, top: i32) -> i32 {
    let depth = x - d * d / 63;
    if depth < 0 {
        return 0;
    }
    if y == 4 {
        return CARBON;
    }
    if depth == 0 && y != 5 {
        return 0;
    }
    if depth <= 4 && ((6)..=(12)).contains(&(y)) {
        if d <= 12 - (y - 6) / 2 {
            return if y % 2 == 0 {
                CARBON
            } else {
                VENT
            };
        }
        if ((15)..=(21)).contains(&(d)) && y <= 11 {
            return if y == 8 {
                TRIM
            } else {
                VENT
            };
        }
    }
    if ((12)..=(21)).contains(&(d)) && ((1)..=(5)).contains(&(depth)) && y >= top - 2 {
        if d == 21 {
            return 0xff982f;
        }
        if depth <= 2 && y >= top - 1 {
            return 0xffffff;
        }
        if depth == 4 && ((15)..=(20)).contains(&(d)) {
            return 0x80dbff;
        }
        return 0x192334;
    }
    if y <= 6 || y < top - 1 {
        return CHERRY;
    }
    if y == top {
        SCARLET
    } else {
        GLINT
    }
}

pub fn tail(x: i32, y: i32, d: i32, top: i32) -> i32 {
    let depth = 111 - x - d * d / 94;
    if depth < 0 {
        return 0;
    }
    if y >= 22 {
        if depth <= 2 && y == top {
            return CARBON;
        }
        if y == top {
            return GLINT;
        }
        return CHERRY;
    }
    if ((15)..=(20)).contains(&(y)) && depth <= 4 {
        let ring = ((d - 15)).pow(2) + ((y - 17)).pow(2);
        if ((4)..=(6)).contains(&(ring)) && y >= 17 {
            return 0xffaf65;
        }
        if ((2)..=(8)).contains(&(ring)) {
            return 0xff3026;
        }
        if y == 17 && d < 14 {
            return 0xff4751;
        }
        if y == 16 && d < 14 {
            return 0xda0621;
        }
        return VENT;
    }
    if y <= 11 {
        let pipe = ((d - 14)).pow(2) + ((y - 8)).pow(2);
        if pipe <= 2 {
            return VENT;
        }
        if pipe <= 5 {
            return 0xeff3ff;
        }
        if depth <= 1 && y < 7 && d % 5 != 0 {
            return 0;
        }
        return if y == 10 {
            TRIM
        } else {
            CARBON
        };
    }
    if y == 14 {
        SCARLET
    } else {
        CHERRY
    }
}

pub fn surface(x: i32, d: i32, dx: i32) -> i32 {
    let crown = deck(x);
    let ridge = (8 - (d - 17).abs()).clamp(0, 6);
    let bulge = (18 - dx.abs()).max(0) * ridge / (if x < 55 {
        20
    } else {
        39
    });
    let mut top = crown + bulge - (d - 19).max(0) / 2;
    if d >= 14 {
        top = top.max(24 - dx * dx / 30);
    }
    if x >= 102 {
        top += (x - 102) / 3;
    }
    top
}

pub fn paint(x: i32, y: i32, d: i32) -> i32 {
    let dx = if x < 55 {
        x - 23
    } else {
        x - 87
    };
    let radius_sq = ((2 * dx)).pow(2) + ((2 * y - 21)).pow(2);
    if radius_sq <= (24_i32).pow(2) && d >= 14 {
        return wheel(dx, y, d);
    }
    if y < 4 {
        return 0;
    }
    if ((40)..=(45)).contains(&(x)) && d >= 21 && ((24)..=(26)).contains(&(y)) {
        if x == 40 && d >= 24 {
            return 0;
        }
        if x == 45 && y == 25 {
            return 0x627d94;
        }
        return if y == 24 {
            CARBON
        } else {
            SCARLET
        };
    }
    if ((42)..=(43)).contains(&(x)) && ((18)..=(22)).contains(&(d)) && ((22)..=(24)).contains(&(y)) {
        return CARBON;
    }
    let top = surface(x, d, dx);
    if y > top {
        return if y > 21 {
            canopy(x, y, d)
        } else {
            0
        };
    }
    let lip = radius_sq <= (26_i32).pow(2) && d >= 14;
    let mut edge = width(x);
    if !lip && y > 5 {
        edge -= (14 - y).max(0) / 4;
    }
    if d > edge {
        return 0;
    }
    if x <= 13 {
        return nose(x, y, d, top);
    }
    if x >= 102 {
        return tail(x, y, d, top);
    }
    if y == 4 {
        return CARBON;
    }
    if lip && d == edge && y >= 9 {
        return GLINT;
    }
    if d >= edge - 3 && ((36)..=(74)).contains(&(x)) {
        let scoop = x + (y - 6) * 3 / 4;
        if scoop >= 74 && ((8)..=(19)).contains(&(y)) && x <= 72 {
            if scoop == 74 || y == 8 {
                return WINE;
            }
            if d >= edge - 1 && x < 72 {
                return 0;
            }
            if x == 70 {
                return TRIM;
            }
            return VENT;
        }
        if x == 39 || scoop == 72 || (y == 7 && ((39)..=(69)).contains(&(x))) {
            return WINE;
        }
        if y == 18 && ((56)..=(59)).contains(&(x)) {
            return 0x571125;
        }
    }
    if y == top {
        if ((14)..=(32)).contains(&(x)) && d == 8 + (x - 14) / 5 {
            return WINE;
        }
        if ((17)..=(26)).contains(&(x)) && ((4 + (26 - x) / 4)..=(8)).contains(&(d)) {
            return if x % 3 == 0 {
                0x4c1824
            } else {
                CARBON
            };
        }
        if ((86)..=(99)).contains(&(x)) && d <= 10 && x % 4 <= 1 {
            return CARBON;
        }
        if ((16)..=(17)).contains(&(d)) && dx.abs() <= 16 {
            return GLINT;
        }
        return SCARLET;
    }
    if y == top - 1 {
        return 0xfc3631;
    }
    if ((6)..=(8)).contains(&(y)) {
        return WINE;
    }
    if y >= 15 || y == 5 {
        SCARLET
    } else {
        CHERRY
    }
}

fn main() -> std::io::Result<()> {
    let mut pixels: Vec<u8> = Vec::new();
    for y in 0..38 {
        for z in 0..52 {
            let d = if z < 26 {
                25 - z
            } else {
                z - 26
            };
            for x in 0..112 {
                let color = paint(x, y, d);
                pixels.extend_from_slice(&color.to_le_bytes());
            }
        }
    }
    std::io::stdout().write_all(&pixels)
}
