use std::io::Write;

pub const INK: u32 = 0x10121b;

pub const CARBON: u32 = 0x222632;

pub const STEEL: u32 = 0x444957;

pub const RUBY: u32 = 0x910e22;

pub const RED: u32 = 0xe51623;

pub const SCARLET: u32 = 0xff322c;

pub const GLINT: u32 = 0xff6551;

pub fn wheel(dx: i32, dy: i32, d: i32, radius_sq: i32) -> u32 {
    if radius_sq > 132 || d < 15 || d > 24 {
        return 0;
    }
    if radius_sq > 77 {
        if radius_sq > 119 && (d == 24 || d == 15) {
            return 0;
        }
        if d == 17 || d == 21 {
            return INK;
        }
        if radius_sq > 109 && dy > 2 {
            return 0x30313a;
        }
        return if radius_sq < 94 {
            0x282933
        } else {
            0x181921
        };
    }
    if d < 22 {
        return INK;
    }
    if radius_sq >= 62 {
        return if dy > 0 {
            0xedece4
        } else {
            0x929aa9
        };
    }
    if radius_sq >= 53 {
        return 0x151720;
    }
    if radius_sq <= 1 {
        return 0xf1ae44;
    }
    if radius_sq <= 5 {
        return STEEL;
    }
    let angle = (dx as f64).atan2((dy as f64)) * 5.0 + (radius_sq as f64) * 0.023;
    if angle.cos() > 0.59 {
        return if angle.sin() > 0.3 {
            0xaebace
        } else {
            0xf6f5ee
        };
    }
    if d == 24 {
        return 0;
    }
    if dx >= 5 && dy.abs() <= 3 {
        return 0xf58517;
    }
    if radius_sq < 38 {
        CARBON
    } else {
        INK
    }
}

pub fn glass(x: i32, y: i32, d: i32) -> u32 {
    let reflection = x + d - y * 2;
    if ((12)..=(14)).contains(&(reflection)) {
        return 0x749bb2;
    }
    if ((7)..=(11)).contains(&(reflection)) {
        return 0x507896;
    }
    if y > 29 {
        return 0x385975;
    }
    if y > 25 {
        return 0x284058;
    }
    0x182439
}

pub fn canopy(x: i32, y: i32, d: i32) -> u32 {
    let h = y - 21;
    let edge = 19 - (h + 1) / 3;
    let front = 30 + (h * 3) / 2 + d * d / 50;
    let back = 96 - h * 2 - d * d / 52;
    if d > edge || x < front || x > back || h > 13 {
        return 0;
    }
    if h >= 12 {
        if h == 13 && (d > 12 || x < 53 || x > 68) {
            return 0;
        }
        if d == edge {
            return GLINT;
        }
        return if d >= 12 {
            SCARLET
        } else {
            RED
        };
    }
    if d >= edge - 1 {
        if x < front + 2 || x > back - 4 {
            return SCARLET;
        }
        if h == 1 || h == 11 || x == front + 2 || x >= back - 6 {
            return INK;
        }
        if ((68 - h / 4)..=(69 - h / 4)).contains(&(x)) {
            return INK;
        }
        return glass(x, y, d);
    }
    if x > 69 {
        if d >= 13 {
            return RED;
        }
        if h % 2 == 0 {
            return CARBON;
        }
        return if h > 6 {
            0x26374a
        } else {
            INK
        };
    }
    if d == edge - 2 || h == 1 || h == 11 {
        return INK;
    }
    glass(x, y, d)
}

pub fn nose(y: i32, d: i32) -> u32 {
    if y <= 5 {
        return if y == 4 {
            INK
        } else {
            STEEL
        };
    }
    if d <= 12 - (y - 6) / 2 && y <= 11 {
        if y == 11 {
            return STEEL;
        }
        return if y == 8 {
            CARBON
        } else {
            INK
        };
    }
    if ((14)..=(20)).contains(&(d)) && ((7)..=(11)).contains(&(y)) {
        return if y == 9 {
            STEEL
        } else {
            INK
        };
    }
    if y < 8 {
        RUBY
    } else {
        RED
    }
}

pub fn tail(y: i32, d: i32) -> u32 {
    let pipe = (d - 15) * (d - 15) + (y - 8) * (y - 8);
    if pipe <= 2 {
        return INK;
    }
    if pipe <= 5 {
        return 0xa2aabe;
    }
    if y <= 8 {
        return if d % 4 == 2 {
            STEEL
        } else {
            INK
        };
    }
    if ((14)..=(19)).contains(&(y)) {
        if y == 17 && ((7)..=(21)).contains(&(d)) {
            return 0xff9771;
        }
        if y == 18 && ((12)..=(21)).contains(&(d)) {
            return 0xff2518;
        }
        if y == 16 && d >= 2 {
            return 0xfa0b24;
        }
        if y == 15 && d >= 7 {
            return 0x740f22;
        }
        return INK;
    }
    if y > 19 {
        SCARLET
    } else {
        RUBY
    }
}

pub fn flank(x: i32, y: i32) -> u32 {
    if y == 4 {
        return CARBON;
    }
    if x >= 104 && ((16)..=(17)).contains(&(y)) {
        return 0xff392a;
    }
    if y == 5 {
        return SCARLET;
    }
    if y <= 7 {
        return RUBY;
    }
    if ((36)..=(74)).contains(&(x)) {
        let hinge = 38 + (y - 13).abs() / 4;
        let latch = 72 - y / 3;
        if x == hinge || x == latch || (y == 8 && ((hinge)..=(latch)).contains(&(x))) {
            return 0x670e20;
        }
        if y == 19 && ((61)..=(65)).contains(&(x)) {
            return CARBON;
        }
        if y < 10 + (x - 36) / 8 {
            return RUBY;
        }
    }
    if y == 13 && ((7)..=(9)).contains(&(x)) {
        return 0xffaa39;
    }
    if y == 20 {
        return GLINT;
    }
    if y >= 18 {
        return SCARLET;
    }
    if y < 12 {
        0xbd0c20
    } else {
        RED
    }
}

pub fn half_width(x: i32, y: i32) -> i32 {
    let mut width = 22;
    if ((12)..=(33)).contains(&(x)) || ((76)..=(100)).contains(&(x)) {
        width += 2;
    }
    if ((7)..=(11)).contains(&(x)) || ((70)..=(75)).contains(&(x)) || ((101)..=(105)).contains(&(x)) {
        width += 1;
    }
    if ((7)..=(12)).contains(&(y)) {
        width -= 1;
    }
    if ((42)..=(63)).contains(&(x)) && ((10)..=(15)).contains(&(y)) {
        width -= 1;
    }
    width
}

pub fn deck_height(x: i32, d: i32, finish: i32) -> i32 {
    let mut deck = if x < 36 {
        15 + x / 6
    } else {
        21
    };
    if x >= 80 {
        deck += 1;
    }
    if x >= finish - 3 && d < 22 {
        deck += 1;
    }
    let axle = (x - 23).abs().min((x - 87).abs());
    let crown = 25 - axle * axle / 39 - (d - 19) * (d - 19) / 12;
    if ((7)..=(30)).contains(&(x)) && d >= 6 + x / 5 {
        deck += 1;
    }
    deck.max(crown)
}

pub fn body(x: i32, y: i32, d: i32, radius_sq: i32) -> u32 {
    if y < 4 {
        return 0;
    }
    if ((24)..=(25)).contains(&(y)) && d <= 22 && ((106)..=(110)).contains(&((x + d / 10))) {
        return if y == 25 {
            SCARLET
        } else {
            CARBON
        };
    }
    let start = d * d / 60;
    let finish = 111 - d * d / 105;
    if x < start || x > finish {
        return 0;
    }
    if radius_sq <= 166 && d >= 14 {
        return 0;
    }
    if radius_sq <= 166 && d >= 11 && y < 16 {
        return INK;
    }
    let width = half_width(x, y);
    if d > width {
        return 0;
    }
    if d >= 20 && ((9)..=(18)).contains(&(y)) && x <= 76 - y / 3 {
        if ((78)..=(80)).contains(&((x + y))) {
            return RUBY;
        }
        if x + y >= 81 {
            if d > 20 && y >= 11 {
                return 0;
            }
            return INK;
        }
    }
    let mut top = deck_height(x, d, finish);
    if d >= width - 1 {
        top -= 1;
    }
    if y > top {
        return 0;
    }
    if x < 17 && ((12)..=(21)).contains(&(d)) {
        let sweep = x - d + 9;
        if ((-1)..=(3)).contains(&(sweep)) && y >= top - 3 {
            if sweep == 3 || d == 12 || sweep == -1 {
                return INK;
            }
            if d == 21 {
                return 0xffad38;
            }
            return if sweep == 0 || sweep == 2 {
                0xf3ffff
            } else {
                0x30516c
            };
        }
    }
    if x == start && ((12)..=(19)).contains(&(d)) && y == 14 {
        return 0xeaffff;
    }
    if x == start && ((11)..=(20)).contains(&(d)) && ((13)..=(15)).contains(&(y)) {
        return INK;
    }
    if x <= start + 1 {
        return nose(y, d);
    }
    if x >= finish - 1 {
        return tail(y, d);
    }
    if x >= finish - 3 && y == top {
        return SCARLET;
    }
    if d >= width - 1 {
        if radius_sq <= 192 {
            return RUBY;
        }
        if radius_sq <= 218 {
            return SCARLET;
        }
        return flank(x, y);
    }
    if y == top {
        if x < 35 {
            let ridge = 6 + x / 5;
            if d == ridge {
                return GLINT;
            }
            if d == ridge - 1 {
                return 0xc51120;
            }
            if ((21)..=(28)).contains(&(x)) && ((5)..=(8)).contains(&(d)) && x % 3 != 0 {
                return CARBON;
            }
        }
        if ((91)..=(102)).contains(&(x)) && d <= 11 && x % 3 != 0 {
            return CARBON;
        }
        if d == 19 {
            return GLINT;
        }
        if d >= 15 {
            return SCARLET;
        }
    }
    RED
}

pub fn cell(x: i32, y: i32, d: i32) -> u32 {
    let dx = if x < 55 {
        x - 23
    } else {
        x - 87
    };
    let dy = y - 11;
    let radius_sq = dx * dx + dy * dy;
    let tire = wheel(dx, dy, d, radius_sq);
    if tire != 0 {
        return tire;
    }
    if ((43)..=(48)).contains(&(x)) && d >= 18 {
        if ((22)..=(24)).contains(&(y)) && d <= 23 && x <= 45 {
            return CARBON;
        }
        if d >= 22 && ((24)..=(26)).contains(&(y)) {
            if x == 48 && y == 25 {
                return 0x89b1c6;
            }
            if y == 26 && (d == 25 || x == 43) {
                return 0;
            }
            return if y == 24 {
                INK
            } else {
                SCARLET
            };
        }
    }
    if y > 21 {
        let cabin = canopy(x, y, d);
        if cabin != 0 {
            return cabin;
        }
    }
    body(x, y, d, radius_sq)
}

fn main() {
    let mut pixels = Vec::new();
    for y in 0..38 {
        for z in 0..52 {
            let d = if z < 26 {
                25 - z
            } else {
                z - 26
            };
            for x in 0..112 {
                pixels.extend_from_slice(&cell(x, y, d).to_le_bytes());
            }
        }
    }
    std::io::stdout().write_all(&pixels).unwrap();
}
