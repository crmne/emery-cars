use std::io::Write;

pub const INK: i32 = 0x090d16;

pub const CARBON: i32 = 0x202633;

pub const STEEL: i32 = 0x515e70;

pub const SCARLET: i32 = 0xe51323;

pub const CHERRY: i32 = 0xb3061a;

pub const WINE: i32 = 0x740c20;

pub const GLINT: i32 = 0xff5140;

pub fn square(n: i32) -> i32 {
    n * n
}

pub fn wheel(dx: i32, dy: i32, w: i32, r2: i32) -> i32 {
    if r2 > 130 || w < 15 || w > 24 {
        return 0;
    }
    if r2 > 76 || w == 15 {
        if r2 > 113 && (w == 15 || w == 24) {
            return 0;
        }
        if r2 <= 92 && w == 24 {
            return 0x353943;
        }
        if w == 18 || w == 21 || r2 < 105 {
            return 0x11131b;
        }
        return if dy > 2 {
            0x333743
        } else {
            0x20222b
        };
    }
    if w >= 23 {
        if r2 >= 60 {
            return if dy >= 0 {
                0xf0f6fa
            } else {
                0x9caabb
            };
        }
        if r2 <= 2 {
            return 0xffb52c;
        }
        if r2 <= 6 {
            return CARBON;
        }
        let angle = (dx as f64).atan2((dy as f64));
        if (angle * 5.0).cos() > 0.6 - 8.0 / (r2 as f64) {
            return if dx + dy > 0 {
                0xe0edf7
            } else {
                0xa2b4c9
            };
        }
        return 0;
    }
    if ((4)..=(6)).contains(&(dx)) && dy.abs() <= 2 {
        return 0xff4924;
    }
    if r2 > 45 || (dx + dy * 2) % 5 == 0 {
        return INK;
    }
    0x202431
}

pub fn canopy(x: i32, y: i32, w: i32) -> i32 {
    let h = y - 21;
    if h < 0 || h > 13 {
        return 0;
    }
    let front = 33 + h * 3 / 2 + square(w) / 55;
    let back = 96 - h * 2 - square(w) / 43;
    let edge = 20 - (h + 1) / 3 - square(x - 60) / 240;
    if x < front || x > back || w > edge {
        return 0;
    }
    if h == 13 && (w > 12 || x < 55 || x > 66) {
        return 0;
    }
    if h >= 12 {
        return if w >= 13 {
            GLINT
        } else {
            0xf32028
        };
    }
    if w >= edge - 1 {
        let sill = 1 + square(x - 48) / 240;
        if h > sill && h < 11 && x > front + 1 && x < 83 - h {
            if h == sill + 1 || h == 10 || ((66)..=(67)).contains(&(x)) {
                return INK;
            }
            if ((55)..=(58)).contains(&((x + h))) {
                return 0x426078;
            }
            return if h > 6 {
                0x293f57
            } else {
                0x162638
            };
        }
        return if w == edge {
            SCARLET
        } else {
            GLINT
        };
    }
    if w <= 15 - h / 4 && (x <= front + 4 || x >= back - 6) {
        if h == 0 || h == 11 || w == 15 - h / 4 {
            return INK;
        }
        if ((9)..=(11)).contains(&((w + h / 2))) {
            return 0x557992;
        }
        return if h > 7 {
            0x3d5973
        } else {
            0x243b53
        };
    }
    SCARLET
}

pub fn mirror(x: i32, y: i32, w: i32) -> i32 {
    if ((43)..=(45)).contains(&(x)) && ((18)..=(22)).contains(&(w)) && ((23)..=(24)).contains(&(y)) {
        return INK;
    }
    if !(((42)..=(46)).contains(&(x)) && w >= 21 && ((24)..=(26)).contains(&(y))) {
        return 0;
    }
    if (w == 25 || w == 21) && x != 44 {
        return 0;
    }
    if y == 24 {
        return CARBON;
    }
    if x == 46 && y == 25 {
        return 0x95bdcf;
    }
    if y == 26 {
        GLINT
    } else {
        SCARLET
    }
}

pub fn fascia(y: i32, w: i32, depth: i32) -> i32 {
    if y == 4 && w >= 14 {
        return STEEL;
    }
    if y <= 4 {
        return CARBON;
    }
    if ((6)..=(12)).contains(&(y)) && w <= 9 + (y - 6) / 2 {
        if y == 12 {
            return STEEL;
        }
        return if (w + y) % 3 == 0 {
            CARBON
        } else {
            INK
        };
    }
    if ((6)..=(11)).contains(&(y)) && ((15)..=(20)).contains(&(w)) {
        return if y == 8 || y == 10 {
            STEEL
        } else {
            INK
        };
    }
    if ((12)..=(21)).contains(&(w)) {
        let line = 14 + (w - 12) / 4 + depth / 2;
        if w == 21 && y == line {
            return 0xffac20;
        }
        if y == line || (w == 12 && y == line - 1) {
            return 0xeaffff;
        }
        if y == line - 1 && w % 3 != 0 {
            return 0x85cbee;
        }
        if (y - line).abs() <= 2 {
            return INK;
        }
    }
    if y < 8 {
        CHERRY
    } else {
        SCARLET
    }
}

pub fn tail(y: i32, w: i32) -> i32 {
    if ((5)..=(9)).contains(&(y)) && ((12)..=(21)).contains(&(w)) {
        let pipe = square((w - 16).abs() - 2) + square(y - 7);
        if pipe <= 1 {
            return INK;
        }
        if pipe <= 5 {
            return 0xb1bdcb;
        }
    }
    if y <= 8 {
        return if w % 5 == 0 {
            INK
        } else {
            CARBON
        };
    }
    if ((10)..=(12)).contains(&(y)) && w <= 18 {
        return if y == 11 {
            CARBON
        } else {
            INK
        };
    }
    if ((14)..=(19)).contains(&(y)) {
        if y == 17 {
            return 0xff2031;
        }
        if ((10)..=(21)).contains(&(w)) && y == 18 {
            return 0xffb16d;
        }
        if ((10)..=(21)).contains(&(w)) && y == 16 && w % 3 == 1 {
            return 0xff4146;
        }
        if ((9)..=(21)).contains(&(w)) && (y == 15 || w == 21) {
            return 0xef001e;
        }
        return if y == 16 {
            0x410d20
        } else {
            INK
        };
    }
    if y <= 11 {
        WINE
    } else {
        CHERRY
    }
}

pub fn flank(x: i32, y: i32, depth: i32) -> i32 {
    if y == 18 && ((10)..=(104)).contains(&(x)) {
        return GLINT;
    }
    if ((35)..=(75)).contains(&(x)) {
        let hinge = 38 + (20 - y) / 5;
        let seam = 67 + (y - 13) / 3;
        if x == hinge || x == seam || (y == 7 && ((hinge)..=(seam)).contains(&(x))) {
            return WINE;
        }
        if ((61)..=(65)).contains(&(x)) && y == 16 {
            return STEEL;
        }
        if x > seam && x <= 75 && ((8 + (75 - x) / 2)..=(16)).contains(&(y)) {
            if depth == 0 {
                return 0;
            }
            return if y % 3 == 0 {
                CARBON
            } else {
                INK
            };
        }
        if y == 7 + (x - 35) / 6 {
            return GLINT;
        }
        if y <= 8 + (x - 35) / 6 {
            return CHERRY;
        }
    }
    if y < 7 {
        return WINE;
    }
    if y < 13 {
        return CHERRY;
    }
    SCARLET
}

pub fn body(x: i32, y: i32, w: i32, dx: i32, arch: i32) -> i32 {
    if y < 3 {
        return 0;
    }
    if ((105)..=(110)).contains(&(x)) && w <= 21 && ((22)..=(23 + (x - 105) / 2)).contains(&(y)) {
        if y == 22 {
            return SCARLET;
        }
        return if y == 25 {
            CARBON
        } else {
            GLINT
        };
    }
    let nose = square(w) / 80 + (if y > 12 {
        (y - 12) / 2
    } else {
        0
    });
    let stern = 111 - square(w) / 110;
    if x >= 99 && w <= 10 && w % 5 == 0 && y <= 6 {
        return if y == 3 {
            STEEL
        } else {
            INK
        };
    }
    if x < nose || x > stern {
        return 0;
    }
    let flare = (100 - square(dx) / 3).clamp(0, 100);
    let mut width = 22 + flare / 30;
    if y >= 24 {
        width -= 1;
    }
    if ((6)..=(11)).contains(&(y)) && x < 66 {
        width -= 1;
    }
    if w > width {
        return 0;
    }
    let mut deck = 15 + (x * 2 / 11).min(6);
    if x >= 72 {
        deck += 1;
    }
    if x >= 106 {
        deck += 1;
    }
    let ridge = (6 - (w - 18).abs()).max(0);
    let mut top = deck + ridge * flare / 100;
    top -= (w - 20).max(0) / 2;
    if w >= 10 && dx.abs() <= 15 {
        let crown = 25 - square(dx) / 17 - square(w - 19) / 9;
        top = top.max(crown);
    }
    if y > top {
        return 0;
    }
    if w >= 15 && arch <= 188 {
        if arch <= 155 {
            return 0;
        }
        return if y >= 18 {
            GLINT
        } else {
            CHERRY
        };
    }
    if x <= nose + 3 {
        return fascia(y, w, x - nose);
    }
    if x >= stern - 2 && y < 20 {
        return tail(y, w);
    }
    if x >= stern - 2 && y == 20 {
        return WINE;
    }
    if y == 3 {
        return INK;
    }
    if y == 4 {
        return CARBON;
    }
    if w >= width - 1 {
        return flank(x, y, width - w);
    }
    if y == top {
        if x >= 106 && w <= 21 {
            return GLINT;
        }
        if ((10)..=(33)).contains(&(x)) {
            if w == 8 + x / 6 {
                return CHERRY;
            }
            if w == 9 + x / 6 {
                return GLINT;
            }
            if ((4)..=(8)).contains(&(w)) && ((20 + w / 2)..=(27 + w / 2)).contains(&(x)) {
                return if (x - w / 2) % 3 == 0 {
                    STEEL
                } else {
                    INK
                };
            }
        }
        if ridge == 6 && flare > 0 {
            return GLINT;
        }
        return 0xf62a2c;
    }
    SCARLET
}

pub fn voxel(x: i32, y: i32, w: i32) -> i32 {
    let dx = if x < 55 {
        x - 22
    } else {
        x - 88
    };
    let dy = y - 11;
    let arch = square(dx) + square(dy.max(0));
    if w >= 15 && arch <= 155 {
        return wheel(dx, dy, w, square(dx) + square(dy));
    }
    let pod = mirror(x, y, w);
    if pod != 0 {
        return pod;
    }
    let roof = canopy(x, y, w);
    if roof != 0 {
        return roof;
    }
    body(x, y, w, dx, arch)
}

fn main() {
    let mut pixels = Vec::with_capacity(112 * 38 * 52 * 4);
    for y in 0..38 {
        for z in 0..52 {
            let w = if z < 26 {
                25 - z
            } else {
                z - 26
            };
            for x in 0..112 {
                pixels.extend_from_slice(&voxel(x, y, w).to_le_bytes());
            }
        }
    }
    std::io::stdout().write_all(&pixels).unwrap();
}
