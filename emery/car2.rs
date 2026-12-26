use std::io::Write;

pub const CARBON: i32 = 0x141823;

pub const SHADOW: i32 = 0x080b12;

pub const RUBY: i32 = 0x920d21;

pub const SCARLET: i32 = 0xe51624;

pub const FLARE: i32 = 0xff4140;

pub fn square(n: f64) -> f64 {
    n * n
}

pub fn profile(x: f64, stations: &[(f64, f64)]) -> f64 {
    for pair in stations.windows(2) {
        let (a, left) = pair[0];
        let (b, right) = pair[1];
        if x <= b {
            return left + (right - left) * (x - a) / (b - a);
        }
    }
    stations[stations.len() - 1].1
}

pub fn wheel(dx: f64, dy: f64, r: f64, z: i32) -> i32 {
    if z < 16 || z > 24 || r > 11.55 {
        return 0;
    }
    if z < 24 {
        if r < 8.5 {
            return CARBON;
        }
        if r > 11.15 && z == 16 {
            return 0;
        }
        if z == 18 || z == 21 {
            return SHADOW;
        }
        return if r > 11.0 {
            0x242631
        } else {
            0x191922
        };
    }
    if r > 11.1 {
        return 0;
    }
    if r > 10.3 {
        return 0x171723;
    }
    if r > 9.5 {
        return 0x282936;
    }
    if r > 8.5 {
        return 0x10121a;
    }
    if r > 7.6 {
        return if dy > 0.0 {
            0xf3f4ff
        } else {
            0xa2aabe
        };
    }
    if r < 1.1 {
        return 0xffb232;
    }
    if r <= 2.0 {
        return 0x42495b;
    }
    let phase = (dy.atan2(dx) * 5.0 - 1.57).cos();
    let limit = (6.7 / r).min(1.7).cos();
    if phase >= limit {
        return if dy > dx {
            0xe3e9f2
        } else {
            0xaab4c6
        };
    }
    if dx > 3.0 && dx < 6.5 && dy.abs() < 3.0 {
        return 0xff7816;
    }
    if r > 6.4 {
        return SHADOW;
    }
    if r > 4.8 {
        return 0x393e4c;
    }
    0x292c3b
}

pub fn canopy(x: f64, y: f64, z: f64) -> i32 {
    let h = y - 21.0;
    if h < 0.0 {
        return 0;
    }
    let side = 20.7 - 0.37 * h - 0.003 * square(x - 58.0) - z;
    let front = x - 29.0 - h * 1.29 - 0.012 * square(z);
    let rear = 97.0 - x - h * 1.65 - 0.016 * square(z);
    let crown = 36.9 - 0.005 * square(x - 60.0) - 0.007 * square(z) - y;
    if side < 0.0 || front < 0.0 || rear < 0.0 || crown < 0.0 {
        return 0;
    }
    let roof = x >= 51.0 && x <= 69.0 && crown < 1.4;
    let pillar = front < 2.6 || rear < 6.0;
    if roof || (side < 3.0 && (pillar || crown < 2.0 || ((51.0)..=(69.0)).contains(&(x)) && h > 10.0)) {
        if side < 1.0 && crown < 2.0 {
            return FLARE;
        }
        return if side < 1.0 {
            0xc31225
        } else {
            SCARLET
        };
    }
    if side < 1.2 && front >= 2.6 && rear >= 6.0 {
        if front < 4.0 || rear < 8.0 || crown < 2.6 || h < 2.0 {
            return SHADOW;
        }
        if (x + h * 0.22 - 68.0).abs() < 1.2 {
            return CARBON;
        }
        if ((63.0)..=(68.0)).contains(&((x + h * 1.5))) {
            return 0x507491;
        }
        return if h > 8.0 {
            0x35526e
        } else {
            0x1b3047
        };
    }
    if side < 2.5 && rear < 6.0 {
        return RUBY;
    }
    if side < 3.1 || h < 1.0 || crown < 2.2 {
        return CARBON;
    }
    if x > 69.0 {
        if ((5.0)..=(8.0)).contains(&((z - h * 0.35))) {
            return 0x39536b;
        }
        return if h > 8.0 {
            0x273c55
        } else {
            0x19293f
        };
    }
    if ((12.0)..=(15.0)).contains(&((z + h * 0.58))) {
        return 0x7299b3;
    }
    if h > 9.0 {
        return 0x527694;
    }
    if h > 5.0 {
        0x385975
    } else {
        0x253d59
    }
}

pub fn nose(y: i32, z: i32) -> i32 {
    if ((6)..=(12)).contains(&(y)) && z <= 9 + (12 - y) / 2 {
        if y == 7 && z < 10 {
            return 0x363843;
        }
        return if (z + y) % 3 == 0 {
            0x191d28
        } else {
            SHADOW
        };
    }
    if ((6)..=(11)).contains(&(y)) && ((15 - (y - 6) / 2)..=(21)).contains(&(z)) {
        return if y == 8 || y == 10 {
            0x383c46
        } else {
            SHADOW
        };
    }
    if y <= 6 {
        return RUBY;
    }
    if y == 13 {
        return FLARE;
    }
    SCARLET
}

pub fn tail(y: i32, z: i32) -> i32 {
    if ((14)..=(18)).contains(&(y)) {
        if y == 17 && ((11)..=(21)).contains(&(z)) {
            return 0xffb18a;
        }
        if (y == 16 && z < 22) || (y == 15 && ((14)..=(20)).contains(&(z))) {
            return 0xff2437;
        }
        if y == 15 && z < 14 {
            return 0x780c23;
        }
        return SHADOW;
    }
    if y == 12 && ((17)..=(20)).contains(&(z)) {
        return 0xff3a30;
    }
    if y < 8 + z / 6 {
        return CARBON;
    }
    if y < 13 {
        return RUBY;
    }
    SCARLET
}

pub fn paint(x: i32, y: i32, z: i32, edge: f64, top: f64, radius: f64) -> i32 {
    if x < 14 && ((12)..=(22)).contains(&(z)) && y >= 13 {
        let sweep = x - (z - 12) / 2 - 2;
        if ((0)..=(5)).contains(&(sweep)) && top < 3.5 {
            if z == 22 {
                return 0xffae33;
            }
            if sweep == 0 || sweep == 1 || z == 21 {
                return 0xedffff;
            }
            if sweep == 3 && ((15)..=(20)).contains(&(z)) {
                return 0x8ddcff;
            }
            return CARBON;
        }
    }
    if x < 8 && top > 0.8 {
        return nose(y, z);
    }
    if x > 104 && top > 0.8 {
        return tail(y, z);
    }
    if edge < 1.2 && radius < 13.8 {
        return if y >= 17 {
            FLARE
        } else {
            0xbc1022
        };
    }
    if edge < 1.1 && ((35)..=(76)).contains(&(x)) {
        if x >= 65 && x <= 75 && ((8)..=(18)).contains(&(y)) && x + y / 2 >= 74 {
            if x + y / 2 == 74 || y == 18 {
                return RUBY;
            }
            return if x >= 73 {
                SHADOW
            } else {
                0x4c0a19
            };
        }
        if ((59)..=(63)).contains(&(x)) && y == 19 {
            return CARBON;
        }
        if x == 38 || x == 73 - y / 2 || y == 7 && ((38)..=(69)).contains(&(x)) {
            return 0x6a0a18;
        }
        if y == 9 + (x - 38) / 5 && x < 67 {
            return 0xff4841;
        }
        if y < 9 + (x - 38) / 7 {
            return RUBY;
        }
    }
    if top < 1.0 && ((15)..=(26)).contains(&(x)) && ((9)..=(12)).contains(&(z)) {
        return if x % 3 == 0 {
            RUBY
        } else {
            CARBON
        };
    }
    if top < 1.0 && ((6)..=(32)).contains(&(x)) {
        let crease = z - 7 - x / 5;
        if crease == 0 {
            return 0xb81221;
        }
        if crease == 1 {
            return 0xff5950;
        }
    }
    if top < 1.0 && ((95)..=(102)).contains(&(x)) && z < 13 {
        return if x % 2 == 0 {
            0x36212c
        } else {
            CARBON
        };
    }
    if top < 1.0 && z > 15 {
        return 0xff3432;
    }
    if edge < 1.5 && top < 2.5 {
        return FLARE;
    }
    if top < 1.0 {
        return 0xff282b;
    }
    if y >= 19 {
        return 0xf4212a;
    }
    if y >= 14 {
        return SCARLET;
    }
    if y >= 9 {
        return 0xc40e21;
    }
    RUBY
}

pub fn car(x: i32, y: i32, z: i32) -> i32 {
    let u = (x as f64);
    let v = (y as f64);
    let w = (z as f64);
    let dx = if x < 55 {
        u - 22.0
    } else {
        u - 89.0
    };
    let dy = v - 11.0;
    let r = (square(dx) + square(dy)).sqrt();
    if z >= 15 && (r < 12.6 || dy < 0.0 && dx.abs() < 12.5) {
        return wheel(dx, dy, r, z);
    }
    if y < 3 {
        return 0;
    }
    if ((41)..=(46)).contains(&(x)) && z >= 21 && ((23)..=(25)).contains(&(y)) {
        if y == 23 || x == 46 {
            return CARBON;
        }
        return if y == 25 {
            FLARE
        } else {
            SCARLET
        };
    }
    if ((42)..=(43)).contains(&(x)) && ((21)..=(23)).contains(&(y)) && ((18)..=(22)).contains(&(z)) {
        return CARBON;
    }
    let lip = x + z * z / 125;
    if ((104)..=(110)).contains(&(lip)) && z <= 21 {
        if y == 23 && lip >= 108 {
            return FLARE;
        }
        if y == 22 && lip >= 106 {
            return SCARLET;
        }
        if y == 21 && lip <= 109 {
            return SCARLET;
        }
    }
    if x >= 106 && y <= 10 {
        let pipe = square(w - 16.0) + square(v - 7.0);
        if x > 109 {
            return 0;
        }
        if pipe <= 2.0 {
            return SHADOW;
        }
        if pipe <= 5.0 {
            return if y > 7 {
                0xe4eafb
            } else {
                0x808594
            };
        }
        if z <= 11 && z % 5 == 1 && x <= 109 && y >= 3 {
            return CARBON;
        }
    }
    let width = profile(u, &[(0.0, 19.0), (7.0, 23.5), (18.0, 25.5), (27.0, 25.5), (43.0, 22.9), (57.0, 22.6), (81.0, 25.6), (97.0, 25.6), (111.0, 20.0)]);
    let edge = width - w - 0.055 * (16.0 - v).max(0.0);
    let start = 1.0 + 0.009 * square(w) + 0.25 * (10.0 - v).max(0.0);
    let finish = 110.0 - 0.009 * square(w) - 0.3 * (12.0 - v).max(0.0);
    if y <= 4 {
        if u < start - 3.5 || u > finish - 1.0 || w > width + 0.3 {
            return 0;
        }
        return if y == 4 {
            0x313442
        } else {
            CARBON
        };
    }
    if edge < 0.0 || u < start || u > finish {
        return 0;
    }
    let deck = profile(u, &[(0.0, 14.0), (10.0, 17.8), (31.0, 21.0), (55.0, 21.5), (74.0, 22.0), (93.0, 23.0), (104.0, 21.0), (111.0, 22.6)]);
    let shoulder = (1.0 - square((w - 19.0) / 9.0)).max(0.0);
    let hump = (1.0 - square(dx / 20.0)).max(0.0);
    let height = deck + shoulder * hump * (if x < 55 {
        6.2
    } else {
        3.4
    }) - 0.24 * square((2.5 - edge).max(0.0));
    if v > height {
        return canopy(u, v, w);
    }
    paint(x, y, z, edge, height - v, r)
}

fn main() -> Result<(), std::io::Error> {
    let mut pixels = Vec::new();
    for y in 0..38 {
        for z in 0..52 {
            for x in 0..112 {
                let color = car(x, y, if z < 26 {
                    25 - z
                } else {
                    z - 26
                });
                pixels.extend_from_slice(&color.to_le_bytes());
            }
        }
    }
    std::io::stdout().write_all(&pixels)
}
