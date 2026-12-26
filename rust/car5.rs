use std::io::{self, Write};

type Color = u32;
const INK: Color = 0x090d16;
const CARBON: Color = 0x202633;
const STEEL: Color = 0x303743;
const RED: Color = 0xdf1021;
const FLAME: Color = 0xfa2530;
const GLOW: Color = 0xff5145;
const SHADOW: Color = 0xa6081c;
const SEAM: Color = 0x60091a;

// Piecewise linear sections through the coachwork.
fn profile(t: f64, knots: &[(f64, f64)]) -> f64 {
    for &[(a, lo), (b, hi)] in knots.array_windows() {
        if t <= b {
            return lo + (hi - lo) * ((t - a) / (b - a)).max(0.0);
        }
    }
    knots.last().unwrap().1
}

// Recess the rotor behind a machined lip and five forged bronze spokes.
fn wheel(dx: f64, dy: f64, z: f64) -> Color {
    let r = dx.hypot(dy);
    let angle = dy.atan2(dx);
    if r > 8.3 {
        if r > 11.35 || z > 23. || (r > 10.6 && z > 22.) {
            return 0;
        }
        return if r > 10.6 && ((angle * 36.).cos() > 0.4 || z == 18. || z == 21.) {
            INK
        } else if r > 9.6 {
            0x191d26
        } else {
            0x10121a
        };
    }
    if z > 23. {
        return 0;
    }
    if r > 7.45 {
        return if dy > 0. { 0xffda92 } else { 0xba783a };
    }
    if r < 1.2 {
        return CARBON;
    }
    let spoke = ((angle - std::f64::consts::FRAC_PI_2) * 5.).cos().acos() / 5.;
    if r < 2.3 || spoke * r < 0.90 {
        return if z < 23. {
            0x87512a
        } else if spoke * r < 0.55 {
            0xffcd76
        } else {
            0xe59a46
        };
    }
    if z > 22. {
        return 0;
    }
    if dx > 3. && dy.abs() < 2.5 {
        return FLAME;
    }
    if r > 6.4 {
        INK
    } else if r > 5. && (angle * 16.).cos() > 0.55 {
        CARBON
    } else {
        STEEL
    }
}

fn glass(x: f64, y: f64, z: f64) -> Color {
    let glint = x + 0.65 * y + 0.45 * z;
    if (65.0..69.0).contains(&glint) || (87.0..89.0).contains(&glint) {
        0x537993
    } else if y >= 31. {
        0x395971
    } else if y >= 27. {
        0x243b53
    } else {
        0x142436
    }
}

fn canopy(x: f64, y: f64, z: f64) -> Color {
    let height = profile(
        x,
        &[
            (28., 18.),
            (48., 32.),
            (54., 34.),
            (65., 34.),
            (71., 33.),
            (93., 22.),
        ],
    ) - 2.2 * (z / 16.).powi(4)
        - 0.32;
    let width = 19.8 - 0.43 * (y - 20.) - ((x - 71.).max(0.) * 0.22);
    if x < 28. || y > height || z > width || x > 93. {
        return 0;
    }
    let front = 32. + (y - 20.) * 1.43;
    let back = 81. - (y - 21.) * 0.9;
    if z >= width - 1.4 && x >= front && x <= back && y <= 31. {
        if x <= front + 1. || x >= back - 1. || y == 31. || y == 21. || x == 65. {
            return INK;
        }
        return glass(x, y, z);
    }
    let edge = width - z;
    if x < 51. && edge > 2.1 {
        return if edge < 3.1 || x == 50. || y <= 20. {
            INK
        } else {
            glass(x, y, z)
        };
    }
    if x >= 71. && z <= 11. {
        return if z == 11. || x == 71. || x >= 90. {
            INK
        } else if x >= 77. && x as i32 % 4 == 0 {
            CARBON
        } else {
            glass(x, y, z)
        };
    }
    if edge < 1. {
        RED
    } else if edge < 3. {
        GLOW
    } else {
        FLAME
    }
}

fn mesh(x: f64, y: f64) -> Color {
    if (x + y) as i32 % 2 == 0 {
        INK
    } else {
        0x191e29
    }
}

// Blend the center deck into the fender line, then carve the fascias and sides.
fn body(x: f64, y: f64, z: f64, radius: f64) -> Color {
    let width = profile(
        x,
        &[
            (0., 15.),
            (4., 21.),
            (11., 23.),
            (23., 24.),
            (38., 22.),
            (53., 21.),
            (68., 22.),
            (83., 24.),
            (101., 24.),
            (111., 19.),
        ],
    );
    let shoulder = profile(
        x,
        &[
            (0., 13.),
            (8., 19.),
            (15., 24.),
            (22., 26.),
            (28., 25.),
            (33., 23.),
            (41., 20.),
            (56., 20.),
            (71., 23.),
            (84., 26.),
            (92., 26.),
            (105., 23.),
            (111., 24.),
        ],
    );
    let deck = profile(
        x,
        &[
            (0., 13.),
            (6., 15.),
            (18., 17.),
            (33., 20.),
            (63., 20.),
            (84., 22.),
            (105., 22.),
            (111., 24.),
        ],
    );
    let edge = width - z;
    let ridge = 12. + x * 0.11;
    let rise = ((z - ridge + 4.) / 8.).clamp(0., 1.);
    let hood_crease = 5. + x * 0.25;
    let bulge = if x < 31. && z > hood_crease && z < ridge {
        0.8
    } else {
        0.
    };
    let height = deck + bulge + (shoulder - deck) * rise - (2. - edge).max(0.) * 1.1;
    let nose = x - (z - 10.).max(0.) * 0.36;
    let tail = 111. - x - (z - 13.).max(0.) * 0.28;

    if y < 4. || edge < 0. || nose < 0. || tail < 0. {
        return 0;
    }
    if y <= 5. {
        if x > 96. && z < 14. && z as i32 % 4 != 1 {
            return 0;
        }
        return if y == 4. { CARBON } else { INK };
    }
    if y > height {
        return canopy(x, y, z);
    }

    // Splitter, central grille and flanking brake ducts.
    if nose < 5. && y < 13. {
        if z <= 11. - (y - 6.) * 0.45 || (z >= 14. && z <= 19. && y <= 11.) {
            if nose < 2. {
                return 0;
            }
            return if z >= 14. && (y == 8. || y == 10.) {
                STEEL
            } else {
                mesh(z, y)
            };
        }
        return if y == 6. || y == 12. { FLAME } else { SHADOW };
    }
    // Swept projector housings with two strips of ice-blue light.
    let lamp = x - (z - 11.) * 0.64;
    if (11.0..=20.0).contains(&z) && (0.0..=6.5).contains(&lamp) && y >= 13. {
        if z >= 12. && z <= 19. && (lamp < 1.6 || (3.0..4.4).contains(&lamp)) {
            return if y > height - 1. { 0xf3ffff } else { 0x95dfff };
        }
        return if z == 20. && lamp < 3. { 0xff932c } else { INK };
    }
    // Twin exhausts, diffuser and wraparound light bar.
    if tail < 5. {
        if y <= 11. {
            let pipe = (z - 16.).abs().hypot(y - 8.);
            return if pipe < 1.7 {
                INK
            } else if pipe < 2.6 {
                0xb7c2ce
            } else if y == 11. {
                SHADOW
            } else {
                CARBON
            };
        }
        if (15.0..=20.0).contains(&y) {
            if (y == 19. || y == 18. && z > 18.) && z < 21.
                || y == 17. && (10.0..=20.0).contains(&z)
            {
                return if z > 8. { 0xff4937 } else { 0xfa1234 };
            }
            return mesh(z, y);
        }
        if y >= 23. {
            return if y == 24. { STEEL } else { CARBON };
        }
    }

    if edge <= 2. && radius < 14. {
        return if radius < 13. { SHADOW } else { FLAME };
    }
    if y >= height - 1. && edge >= 2. {
        if x < 34. {
            if (z - ridge).abs() < 0.65 {
                return GLOW;
            }
            if (z - ridge + 1.3).abs() < 0.6 {
                return SHADOW;
            }
            if (16.0..=24.0).contains(&x) && z >= hood_crease - 5. && z <= hood_crease - 1. {
                return if x as i32 % 3 == 0 { STEEL } else { INK };
            }
        }
        if x > 91. && x < 102. && z <= 11. && z >= 3. {
            return if x as i32 % 3 == 0 { CARBON } else { INK };
        }
        return if edge <= 5. { GLOW } else { FLAME };
    }
    // The trailing door cut follows the leading edge of the side scoop.
    if edge <= 2. {
        let intake = 72. - (y - 10.) * 0.22;
        if x > 58. && x <= intake && y >= 8. && y < 9. + (x - 58.) * 0.95 {
            if x > intake - 1. {
                return GLOW;
            }
            if edge < 1. {
                return 0;
            }
            return if x < intake - 3. { CARBON } else { INK };
        }
        if (8.0..=20.0).contains(&y) {
            let door = 60. + (y - 8.) * 0.43;
            if (x - door).abs() <= 0.5 || x == 38. || y == 8. && (38.0..61.0).contains(&x) {
                return SEAM;
            }
            if y == 18. && (58.0..63.0).contains(&x) {
                return CARBON;
            }
        }
        if y == 6. {
            return CARBON;
        }
        if y == 7. {
            return FLAME;
        }
        if y < 9. + (x - 38.) * 0.22 && x < 73. || y < 10. {
            return SHADOW;
        }
        if y == shoulder.floor() - 3. {
            return GLOW;
        }
    }
    RED
}

// Reflect the half-car through the gap between the two middle columns.
fn voxel(x: f64, y: f64, z: f64) -> Color {
    let dx = x - if x < 55. { 23. } else { 87. };
    let dy = y - 11.;
    let radius = dx.hypot(dy);
    if z == 14. && radius < 12.5 {
        return INK;
    }
    if z >= 15. && radius < 12.5 {
        return wheel(dx, dy, z);
    }
    if (37.0..=42.0).contains(&x) && z >= 19. {
        if y == 22. && z <= 23. && x >= 40. {
            return CARBON;
        }
        if z >= 22. && (23.0..=25.0).contains(&y) && x <= 41. {
            return if x == 41. {
                STEEL
            } else if y == 23. {
                INK
            } else {
                FLAME
            };
        }
    }
    // Shallow, swept carbon wing with two inboard mounts.
    if (98.0..=109.0).contains(&x) {
        if (102.0..=103.0).contains(&x) && (9.0..=10.0).contains(&z) && (22.0..=27.0).contains(&y) {
            return CARBON;
        }
        let chord = x - (104. - 0.2 * z);
        if (0.0..=5.0).contains(&chord) && z <= 22. {
            if z == 22. && (26.0..=29.0).contains(&y) {
                return RED;
            }
            if y == 27. {
                return INK;
            }
            if y == 28. && chord >= 3. {
                return STEEL;
            }
        }
    }
    body(x, y, z, radius)
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for y in 0..38 {
        for z in 0_i32..52 {
            let lateral = (25 - z).max(z - 26) as f64;
            for x in 0..112 {
                let color = voxel(x as f64, y as f64, lateral);
                out.write_all(&color.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
