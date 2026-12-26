use std::io::Write;

pub const CARBON: u32 = 0x191d28;

pub const SHADOW: u32 = 0x090c15;

pub const RUBY: u32 = 0x930c21;

pub const RED: u32 = 0xe31927;

pub const FLARE: u32 = 0xff4237;

pub const LED: u32 = 0xe6ffff;

pub fn square(n: i32) -> i32 {
    n * n
}

pub fn wheel(dx: i32, dy: i32, s: i32, r: i32) -> u32 {
    if s < 16 && dy < -6 {
        return 0;
    }
    if s < 16 {
        return SHADOW;
    }
    if r > 132 || (s == 24 && r > 116) || s > 24 {
        return 0;
    }
    if r > 76 {
        if s == 24 && r < 100 {
            return 0x323441;
        }
        if s == 23 || s == 18 {
            return 0x232531;
        }
        return 0x151721;
    }
    if r > 58 {
        return if dy > 0 {
            0xf3f4ed
        } else {
            0x999fac
        };
    }
    if r > 51 {
        return 0x363b49;
    }
    if r <= 1 {
        return 0xf6a039;
    }
    if r <= 6 {
        return 0x494e60;
    }
    let horizontal = (dx as f64);
    let angle = (dy as f64).atan2(horizontal) * 5.0;
    let spoke = angle.sin();
    if (r <= 23 && spoke > 0.62) || (r > 23 && spoke > 0.18 && spoke < 0.88) {
        return if angle.cos() > 0.0 {
            0xd5dce1
        } else {
            0x8895a4
        };
    }
    if s == 24 {
        return 0;
    }
    if dx >= 5 && dy.abs() <= 3 {
        return 0xff7926;
    }
    if r < 39 {
        return if (dx + dy) % 3 == 0 {
            0x242939
        } else {
            0x434956
        };
    }
    SHADOW
}

pub fn beam(x: i32) -> i32 {
    match x {
        0..=1 => {
            13 + 3 * x
        }
        2..=6 => {
            17 + x
        }
        7..=14 => {
            23
        }
        15..=32 => {
            24
        }
        33..=39 => {
            23
        }
        40..=64 => {
            22
        }
        65..=73 => {
            23
        }
        74..=99 => {
            24
        }
        100..=106 => {
            23
        }
        _ => {
            23 - square(x - 105) / 5
        }
    }
}

pub fn deck(x: i32, s: i32, axle: i32) -> i32 {
    let mut base = match x {
        0..=4 => {
            13 + x
        }
        5..=34 => {
            17 + (x - 4) / 6
        }
        35..=72 => {
            22
        }
        73..=102 => {
            23
        }
        _ => {
            23 + (x - 102) / 5
        }
    };
    let mut crown = (6 - square(axle) / 54).max(0);
    if x > 55 {
        crown = crown.min(3);
    }
    if ((6)..=(32)).contains(&(x)) && s < 7 + (x - 6) / 4 {
        base += 1;
    }
    base + crown * (s - 10).clamp(0, 7) / 7 - (s - 20).max(0) / 2
}

pub fn glass(x: i32, y: i32, s: i32) -> u32 {
    let reflection = x + s * 2 + y;
    if ((89)..=(92)).contains(&(reflection)) || ((126)..=(128)).contains(&(reflection)) {
        return 0x567c94;
    }
    if ((93)..=(99)).contains(&(reflection)) || ((129)..=(133)).contains(&(reflection)) {
        return 0x38596f;
    }
    match y {
        0..=24 => {
            0x101b2c
        }
        25..=27 => {
            0x182b40
        }
        28..=30 => {
            0x203951
        }
        31..=32 => {
            0x2a4860
        }
        _ => {
            0x42647c
        }
    }
}

pub fn canopy(x: i32, y: i32, s: i32) -> u32 {
    let h = y - 22;
    let edge = 20 - (h * 4 + 2) / 10 - square(x - 59) / 320;
    let front = 30 + h * 3 / 2 + square(s) / 40;
    let back = 98 - h * 2 - square(s) / 44;
    let roof = 36 - square(x - 60) / 110 - square(s) / 100;
    if s > edge || x < front || x > back || y > roof {
        return 0;
    }
    if s >= edge - 1 && y >= roof - 1 {
        return RED;
    }
    if y >= 33 && x >= 49 && x <= 73 {
        return if s >= 13 {
            FLARE
        } else {
            RED
        };
    }
    if s >= edge - 1 {
        if x <= front + 1 || x >= back - 5 || y == 33 {
            return RED;
        }
        if x == front + 2 || x == back - 6 || ((65)..=(66)).contains(&(x)) || y == 23 || y == 32 {
            return CARBON;
        }
        return glass(x, y, s);
    }
    if s == edge - 2 || y <= 23 {
        return CARBON;
    }
    if x > 78 && (y == 26 || y == 29) {
        return CARBON;
    }
    glass(x, y, s)
}

pub fn nose(x: i32, y: i32, s: i32, top: i32, paint: u32) -> u32 {
    if ((3)..=(14)).contains(&(x)) && ((12 + (x - 3) / 3)..=(20)).contains(&(s)) && y >= top - 1 {
        if ((4)..=(5)).contains(&(x)) || (s == 19 && ((5)..=(13)).contains(&(x))) {
            return LED;
        }
        if ((7)..=(8)).contains(&(x)) && s <= 18 {
            return 0x9fe5ff;
        }
        if s == 20 && x >= 10 {
            return 0xff9517;
        }
        return 0x202534;
    }
    if ((6)..=(12)).contains(&(y)) && x < 8 {
        if s <= 12 - (y - 6) / 2 {
            if x < 3 {
                return 0;
            }
            return if (y + s) % 3 == 0 {
                0x292d38
            } else {
                SHADOW
            };
        }
        if ((15)..=(20)).contains(&(s)) && y <= 11 {
            if x < 5 {
                return 0;
            }
            if y == 8 || y == 10 {
                return 0x434956;
            }
            return SHADOW;
        }
    }
    if y == top && ((13)..=(27)).contains(&(x)) {
        if ((6)..=(9)).contains(&(s)) && x >= 16 && x <= 25 {
            return if x % 4 == 0 {
                0x464351
            } else {
                CARBON
            };
        }
        if s == 10 + (x - 13) / 5 {
            return FLARE;
        }
    }
    paint
}

pub fn tail(x: i32, y: i32, s: i32, paint: u32) -> u32 {
    if ((16)..=(20)).contains(&(y)) {
        if x >= 110 && s < 18 {
            return 0;
        }
        if y == 18 && s < 12 {
            return 0xff4650;
        }
        if ((12)..=(21)).contains(&(s)) {
            if y == 19 || (y == 17 && s >= 15) {
                return 0xff9674;
            }
            if y == 18 || s == 21 {
                return 0xff1025;
            }
        }
        return CARBON;
    }
    if y == 24 && x >= 108 {
        return CARBON;
    }
    if y <= 11 {
        let pipe = square((s - 14).abs() - 3) + square(y - 8);
        if pipe <= 2 {
            return SHADOW;
        }
        if pipe <= 6 {
            return if y >= 8 {
                0xcbd6da
            } else {
                0x808694
            };
        }
        if x >= 109 {
            return 0;
        }
        if s % 4 == 1 && y <= 8 {
            return 0x373a44;
        }
        if s <= 19 {
            return SHADOW;
        }
    }
    paint
}

pub fn flank(x: i32, y: i32, paint: u32) -> u32 {
    if ((57)..=(73)).contains(&(x)) && ((7)..=(18)).contains(&(y)) {
        let lip = 72 - (y - 7) / 3;
        if x <= lip && x >= 59 + (y - 7) * 3 / 4 {
            if x == lip - 1 || y == 9 {
                return 0x363744;
            }
            return SHADOW;
        }
        if x == lip + 1 {
            return FLARE;
        }
    }
    if x == 38 + (21 - y) / 6 && ((8)..=(21)).contains(&(y)) {
        return 0x571125;
    }
    if x == 66 - (20 - y) / 2 && ((8)..=(21)).contains(&(y)) {
        return 0x651028;
    }
    if ((59)..=(63)).contains(&(x)) && y == 19 {
        return CARBON;
    }
    if y == 7 && ((40)..=(60)).contains(&(x)) {
        return 0x571125;
    }
    if y == 20 && ((36)..=(73)).contains(&(x)) {
        return FLARE;
    }
    paint
}

pub fn enamel(y: i32, s: i32, top: i32, r: i32) -> u32 {
    if s >= 22 && r < 181 && y >= 11 {
        return 0xb31527;
    }
    if y == top && ((17)..=(20)).contains(&(s)) {
        return FLARE;
    }
    if y == top {
        return 0xf92929;
    }
    if y <= 6 {
        return 0x740d20;
    }
    if y <= 10 {
        return RUBY;
    }
    if y <= 15 {
        return 0xc60e22;
    }
    RED
}

pub fn voxel(x: i32, y: i32, s: i32) -> u32 {
    let dx = if x < 55 {
        x - 23
    } else {
        x - 87
    };
    let dy = y - 11;
    let r = square(dx) + square(dy);
    if s >= 15 && (r < 158 || (dy < 0 && dx.abs() <= 12)) {
        return wheel(dx, dy, s, r);
    }
    if y < 3 || (y <= 4 && x >= 109) {
        return 0;
    }
    if y == 5 && ((36)..=(74)).contains(&(x)) && ((20)..=(23)).contains(&(s)) {
        return CARBON;
    }
    if ((40)..=(42)).contains(&(x)) && ((23)..=(24)).contains(&(y)) && ((18)..=(21)).contains(&(s)) {
        return CARBON;
    }
    if ((39)..=(44)).contains(&(x)) && ((24)..=(26)).contains(&(y)) && s >= 21 {
        if x == 44 && s >= 22 {
            return 0x86bace;
        }
        if y == 24 || s == 21 {
            return CARBON;
        }
        return if y == 26 {
            FLARE
        } else {
            RED
        };
    }
    if ((106)..=(109)).contains(&(x)) && y == 25 && s <= 21 {
        return 0x333743;
    }
    if ((106)..=(108)).contains(&(x)) && y == 24 && s <= 21 {
        return RED;
    }
    let top = deck(x, s, dx);
    if y > top {
        if y > 22 {
            return canopy(x, y, s);
        }
        return 0;
    }
    let width = beam(x);
    if y <= 4 {
        if s > width || (y == 3 && x > 100) {
            return 0;
        }
        return if y == 4 && s == width {
            0x434454
        } else {
            CARBON
        };
    }
    let mut inset = (11 - y).max(0) / 4;
    if y > top - 2 && s > 20 {
        inset += 1;
    }
    if x >= 108 && ((6)..=(10)).contains(&(y)) {
        inset = 0;
    }
    if s > width - inset {
        return 0;
    }
    if x == 0 && y > 5 {
        return 0;
    }
    let paint = enamel(y, s, top, r);
    if x <= 28 {
        return nose(x, y, s, top, paint);
    }
    if x >= 104 {
        return tail(x, y, s, paint);
    }
    if s >= 19 && ((36)..=(74)).contains(&(x)) {
        return flank(x, y, paint);
    }
    paint
}

fn main() -> Result<(), std::io::Error> {
    let mut output = std::io::BufWriter::new(std::io::stdout().lock());
    for y in 0..38 {
        for z in 0..52 {
            let s = if z < 26 {
                25 - z
            } else {
                z - 26
            };
            for x in 0..112 {
                output.write_all(&voxel(x, y, s).to_le_bytes())?;
            }
        }
    }
    output.flush()
}
