use std::io::Write;

pub const INK: i32 = 0x090d16;

pub const CARBON: i32 = 0x1b202b;

pub const EDGE: i32 = 0x373f4a;

pub const WINE: i32 = 0x71091c;

pub const RUBY: i32 = 0xa6081c;

pub const RED: i32 = 0xd91020;

pub const SCARLET: i32 = 0xf32225;

pub const FLARE: i32 = 0xff5140;

pub const ICE: i32 = 0xe9ffff;

pub fn wheel(dx: i32, dy: i32, s: i32) -> i32 {
    let r = dx * dx + dy * dy;
    if s == 15 && r <= 9 {
        return EDGE;
    }
    if r > 113 || s < 16 {
        return 0;
    }
    if r > 62 || s < 23 {
        if s == 24 && r > 99 {
            return INK;
        }
        if r > 100 && s % 3 != 0 {
            return CARBON;
        }
        if ((75)..=(87)).contains(&(r)) && s == 24 {
            return 0x292a32;
        }
        return 0x13141c;
    }
    if s == 24 {
        if r >= 50 {
            return 0xffdf96;
        }
        if r >= 42 {
            return 0xb47839;
        }
        if r == 0 {
            return 0xffba44;
        }
        if r <= 2 {
            return CARBON;
        }
        let a = dx.abs();
        if a == 0 && dy > 0 {
            return 0xffce79;
        }
        if a == 1 && dy >= 3 {
            return 0xbc7636;
        }
        if a >= 2 && dy == (a + 1) / 3 {
            return 0xffce79;
        }
        if a >= 2 && dy == (a + 1) / 3 - 1 {
            return 0xc98b47;
        }
        if dy < 0 && a == (1 - 3 * dy) / 4 {
            return 0xf6be68;
        }
        if dy < -1 && a == (1 - 3 * dy) / 4 + 1 {
            return 0xb87936;
        }
        return 0;
    }
    if dx > 2 && dy.abs() <= 3 {
        return SCARLET;
    }
    if r >= 33 || (dx + dy) % 4 == 0 {
        return INK;
    }
    return EDGE;
}

pub fn glass(x: i32, y: i32, s: i32) -> i32 {
    let band = x + s / 2 + y / 3;
    if band == 53 && s >= 5 {
        return 0x7296ac;
    }
    match band {
        53..=57 | 79..=81 => {
            0x507791
        }
        58..=63 | 82..=88 => {
            0x36536c
        }
        _ => {
            if y > 29 {
                0x263e57
            } else {
                0x162739
            }
        }
    }
}

pub fn canopy(x: i32, y: i32, s: i32) -> i32 {
    let h = y - 20;
    let front = 30 + (h * 3 + s * s / 32) / 2;
    let back = 99 - h * 2 - s * s / 50;
    let width = 21 - (h + 1) / 3;
    if !(((front)..=(back)).contains(&(x)) && s <= width) {
        return 0;
    }
    let roof = 35 - s * s / 135 - (x - 61).abs() / 14;
    if y > roof {
        return 0;
    }
    if y == roof || y >= 34 {
        return if s >= width - 1 {
            FLARE
        } else {
            SCARLET
        };
    }
    let pillar = front + 2;
    let quarter = 87 - h;
    if s >= width - 1 {
        if x <= pillar || x >= quarter {
            return RED;
        }
        if x == pillar + 1 || x >= quarter - 2 || ((65)..=(66)).contains(&(x)) || y == roof - 1 {
            return INK;
        }
    } else if x > 70 {
        if s >= width - 3 {
            return RUBY;
        }
        if x % 5 == 1 && x >= 76 {
            return EDGE;
        }
        if x % 5 <= 2 && x >= 76 {
            return INK;
        }
    } else if x < 54 {
        if s == width - 2 || h <= 1 {
            return INK;
        }
    }
    glass(x, y, s)
}

pub fn mirror(x: i32, y: i32, s: i32) -> i32 {
    if !(((40)..=(45)).contains(&(x)) && s >= 20) {
        return 0;
    }
    if ((42)..=(43)).contains(&(x)) && y == 22 && s <= 24 {
        return CARBON;
    }
    if !(s >= 22 && ((23)..=(25)).contains(&(y))) {
        return 0;
    }
    if x == 40 && s != 24 {
        return 0;
    }
    if x == 45 && y == 24 {
        return 0x92b6c8;
    }
    if y == 23 {
        return INK;
    }
    if y == 25 {
        FLARE
    } else {
        RED
    }
}

pub fn nose(d: i32, y: i32, s: i32) -> i32 {
    if y <= 5 {
        return if y == 4 {
            EDGE
        } else {
            INK
        };
    }
    if y <= 11 {
        let center = s <= 9 + (11 - y) / 2;
        let duct = ((14)..=(20)).contains(&(s)) && y < 11;
        if center || duct {
            if d < 2 {
                return 0;
            }
            if duct && y % 2 == 0 {
                return EDGE;
            }
            if center && (s + y) % 3 == 0 {
                return CARBON;
            }
            return INK;
        }
    }
    if y <= 7 {
        RUBY
    } else {
        RED
    }
}

pub fn tail(d: i32, y: i32, s: i32) -> i32 {
    if y <= 10 {
        let pipe = if s <= 16 {
            s - 14
        } else {
            s - 19
        };
        let radius = pipe * pipe + (y - 7) * (y - 7);
        if radius <= 1 {
            return INK;
        }
        if radius <= 4 {
            return if y > 7 {
                0xe2e1da
            } else {
                0x878792
            };
        }
        if s % 5 == 0 && s < 13 {
            return EDGE;
        }
        return if d < 2 {
            0
        } else {
            CARBON
        };
    }
    if ((15)..=(19)).contains(&(y)) {
        if y == 18 && s < 21 {
            return 0xff4536;
        }
        if ((9)..=(20)).contains(&(s)) && ((16)..=(17)).contains(&(y)) {
            return if (s - y) % 4 == 0 {
                WINE
            } else {
                0xff8971
            };
        }
        return INK;
    }
    if y == 11 {
        WINE
    } else {
        RED
    }
}

pub fn deck(x: i32, s: i32) -> i32 {
    let spine = match x {
        0..=31 => {
            14 + x / 5
        }
        32..=60 => {
            20
        }
        61..=89 => {
            20 + (x - 60) / 8
        }
        _ => {
            23 - (x - 90) / 9
        }
    };
    let front = 24 - (x - 23) * (x - 23) / 45;
    let rear = 25 - (x - 88) * (x - 88) / 64;
    let crown = front.max(rear);
    let rise = (crown - spine).max(0) * (s - 8).clamp(0, 10) / 10;
    spine + rise - (s - 21).max(0) / 2
}

pub fn paint(x: i32, y: i32, s: i32, depth: i32, top: i32) -> i32 {
    if y >= top - 1 && x < 35 {
        let lamp = x - (s - 12) / 2;
        if ((12)..=(21)).contains(&(s)) && ((2)..=(7)).contains(&(lamp)) {
            if ((13)..=(20)).contains(&(s)) && (lamp == 3 || lamp == 5) {
                return ICE;
            }
            if s == 21 && lamp == 4 {
                return 0xffab35;
            }
            return 0x202838;
        }
        if s == 9 + x / 9 && x >= 9 {
            return WINE;
        }
        if s == 10 + x / 9 {
            return FLARE;
        }
        if ((17)..=(26)).contains(&(x)) && ((4)..=(8)).contains(&(s)) && x + s >= 23 {
            return if x % 3 == 0 {
                EDGE
            } else {
                INK
            };
        }
    }
    if y == top && ((95)..=(102)).contains(&(x)) && ((6)..=(14)).contains(&(s)) {
        return if x % 2 == 0 {
            WINE
        } else {
            CARBON
        };
    }
    if y == top && ((18)..=(19)).contains(&(s)) {
        return FLARE;
    }
    if y == top {
        return SCARLET;
    }
    if depth <= 1 {
        if y == 13 && ((7)..=(10)).contains(&(x)) {
            return 0xff922c;
        }
        if y == 12 && ((102)..=(106)).contains(&(x)) {
            return 0xff4332;
        }
        let seam = 39 + (18 - y) / 4;
        let trailing = 68 - (19 - y) / 3;
        if ((seam)..=(trailing)).contains(&(x)) && ((8)..=(20)).contains(&(y)) {
            if x == seam || x == trailing || y == 8 {
                return WINE;
            }
            if y == 18 && ((60)..=(64)).contains(&(x)) {
                return CARBON;
            }
        }
        if ((trailing + 1)..=(76)).contains(&(x)) && ((9)..=(19)).contains(&(y)) && x + y >= 81 {
            if x + y == 81 {
                return RUBY;
            }
            if x + y > 83 {
                return INK;
            }
            return WINE;
        }
        if y == 19 && ((35)..=(67)).contains(&(x)) {
            return FLARE;
        }
        if y < 11 + (x - 36) / 6 && ((35)..=(74)).contains(&(x)) {
            return RUBY;
        }
    }
    if y <= 6 {
        return WINE;
    }
    if y <= 9 {
        return RUBY;
    }
    if y >= 19 {
        SCARLET
    } else {
        RED
    }
}

pub fn voxel(x: i32, y: i32, s: i32) -> i32 {
    if s == 25 {
        return mirror(x, y, s);
    }
    let axle = if x < 55 {
        23
    } else {
        88
    };
    let dx = x - axle;
    let dy = y - 10;
    let r = dx * dx + dy * dy;
    if s >= 15 && r <= 136 {
        return wheel(dx, dy, s);
    }
    if y < 4 {
        return 0;
    }
    if y > 20 {
        let pod = mirror(x, y, s);
        if pod != 0 {
            return pod;
        }
        let cabin = canopy(x, y, s);
        if cabin != 0 {
            return cabin;
        }
    }
    body(x, y, s, dx.abs(), r)
}

pub fn body(x: i32, y: i32, s: i32, distance: i32, r: i32) -> i32 {
    let mut width = 24 - ((distance - 9) / 6).clamp(0, 2);
    width -= (11 - x).max(0) / 3 + (x - 103).max(0) / 3;
    if ((6)..=(12)).contains(&(y)) && distance > 13 {
        width -= 1;
    }
    if y >= 21 {
        width -= 1;
    }
    if s > width {
        return 0;
    }
    let front = x - s * s / 70;
    let back = 111 - x - s * s / 100;
    if front < 0 || back < 0 {
        return 0;
    }
    if front == 0 && ((6)..=(9)).contains(&(y)) && s > 12 {
        return 0;
    }
    let top = deck(x, s);
    if back <= 5 && y > top {
        if y > 24 - back / 2 - s * s / 240 {
            return 0;
        }
        if back == 0 {
            return CARBON;
        }
        return if back == 1 {
            FLARE
        } else {
            RED
        };
    }
    if y > top {
        return 0;
    }
    if ((66)..=(76)).contains(&(x)) && ((9)..=(18)).contains(&(y)) && x + y >= 83 && s >= 19 {
        if s > 20 + (75 - x) / 3 && x < 75 {
            return 0;
        }
        if y % 3 == 0 {
            return EDGE;
        }
        return INK;
    }
    if y == 4 && s == width {
        return EDGE;
    }
    if distance > 12 && y <= 5 && front > 3 && back > 3 {
        return CARBON;
    }
    if s >= 15 && r <= 147 {
        return INK;
    }
    if s >= width - 1 && r <= 170 {
        return if y > 15 {
            FLARE
        } else {
            RUBY
        };
    }
    if front <= 3 && y <= 13 {
        return nose(front, y, s);
    }
    if back <= 3 && y <= 20 {
        return tail(back, y, s);
    }
    paint(x, y, s, width - s, top)
}

fn main() -> Result<(), std::io::Error> {
    let mut pixels = Vec::with_capacity(112 * 38 * 52 * 4);
    for y in 0..38 {
        for z in 0i32..52 {
            let s = (2 * z - 51).abs() / 2;
            for x in 0..112 {
                pixels.extend_from_slice(&voxel(x, y, s).to_le_bytes());
            }
        }
    }
    std::io::stdout().write_all(&pixels)?;
    Ok(())
}
