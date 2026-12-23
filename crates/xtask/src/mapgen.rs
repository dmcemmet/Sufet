//! Draws the text maps in data/maps. Runs offline, so floats are fine here.
//! The results are committed, and may be edited by hand afterwards.

fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h =
        (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ s.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFFFF) as f32 / 65535.0
}
fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let f = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (f(x - xi), f(y - yi));
    let (i, j) = (xi as i32, yi as i32);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(l(hash(i, j, s), hash(i + 1, j, s), u), l(hash(i, j + 1, s), hash(i + 1, j + 1, s), u), v)
}
fn fbm(x: f32, y: f32, s: u32) -> f32 {
    noise(x, y, s) * 0.6 + noise(x * 2.1, y * 2.1, s + 1) * 0.28 + noise(x * 4.3, y * 4.3, s + 2) * 0.12
}

pub fn generate(id: &str) -> String {
    let n: usize = if id == "arwad" { 72 } else { 80 };
    let c = n as f32;
    let seed = match id {
        "sarepta" => 11,
        "arwad" => 23,
        _ => 5,
    };
    // Height above the sea, in tiles from the shore.
    let land = |x: f32, y: f32| -> f32 {
        let wob = (fbm(x / 13.0, y / 13.0, seed) - 0.5) * 16.0;
        match id {
            // Sea to the lower left of the screen, with a round bay and a headland.
            "sarepta" => {
                let shore = c * 0.70 + (x * 0.10) - y;
                let bay = 11.0 - ((x - 40.0).powi(2) + (y - 60.0).powi(2)).sqrt();
                shore + wob * 0.6 - bay.max(0.0) * 1.4
            }
            "arwad" => {
                let d = (((x - c / 2.0) / 1.25).powi(2) + (y - c / 2.0).powi(2)).sqrt();
                25.0 - d + wob * 0.7
            }
            _ => c * 0.74 - y + wob,
        }
    };
    let mut g = vec![vec![','; n]; n];
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = (x as f32, y as f32);
            let h = land(fx, fy);
            let wet = fbm(fx / 9.0, fy / 9.0, seed + 40);
            let wood = fbm(fx / 7.0, fy / 7.0, seed + 60);
            let rock = fbm(fx / 6.0, fy / 6.0, seed + 80);
            let island = id == "arwad";
            g[y][x] = if h < -4.0 {
                '~'
            } else if h < 0.0 {
                '-'
            } else if h < 2.0 {
                '.'
            } else if rock > if island { 0.69 } else { 0.74 } && h > 6.0 {
                '^'
            } else if wet > if island { 0.70 } else { 0.60 } && h > 5.0 && h < 42.0 {
                ';'
            } else if wood > 0.62 && hash(x as i32, y as i32, 9) < 0.72 && h > 4.0 {
                'T'
            } else if wood > 0.45 && hash(x as i32, y as i32, 9) < 0.05 && h > 3.0 {
                'T'
            } else if (0.30..0.44).contains(&wet) && h > 5.0 && !island {
                ':'
            } else if island && (fx - c * 0.42).hypot(fy - c * 0.45) < 3.5 {
                ':'
            } else {
                ','
            };
        }
    }
    // Settle single-tile spikes along the shore so quays find straight edges.
    let wet = |ch: char| ch == '-' || ch == '~';
    for _ in 0..3 {
        let old = g.clone();
        for y in 1..n - 1 {
            for x in 1..n - 1 {
                let k = [(0, 1), (2, 1), (1, 0), (1, 2)].iter().filter(|(a, b)| wet(old[y + b - 1][x + a - 1])).count();
                if wet(old[y][x]) && k <= 1 {
                    g[y][x] = '.';
                }
                if !wet(old[y][x]) && k >= 3 {
                    g[y][x] = '-';
                }
            }
        }
    }
    let road = |g: &mut Vec<Vec<char>>, x: usize, y: usize| {
        if !wet(g[y][x]) && g[y][x] != 'E' {
            g[y][x] = '=';
        }
    };
    if id == "arwad" {
        // Settlers land on the beach nearest the mainland, at the right of the screen.
        let y = n / 2;
        let x = (0..n).rev().find(|x| !wet(g[y][*x])).unwrap();
        for i in 0..8 {
            road(&mut g, x - i, y);
        }
        g[y][x] = 'E';
    } else {
        // The coast road crosses the whole map.
        let y = if id == "sarepta" { 28 } else { 30 };
        for x in 0..n {
            road(&mut g, x, y);
        }
        g[y][n - 1] = 'E';
    }
    g[n - 1][2] = 'S';
    // Fishing grounds: shallow water a little way out.
    let mut found: Vec<(usize, usize)> = vec![];
    for y in (2..n - 2).rev() {
        for x in 2..n - 2 {
            let far = found.iter().all(|(a, b)| a.abs_diff(x) + b.abs_diff(y) > 14);
            if far
                && found.len() < 6
                && g[y][x] == '-'
                && g[y - 1][x] == '-'
                && g[y][x + 1] == '-'
                && (g[y + 1][x] == '~' || g[y][x - 1] == '~')
                && land(x as f32, y as f32) < -3.0
            {
                found.push((x, y));
            }
        }
    }
    for (x, y) in found {
        g[y][x] = '*';
    }
    let mut out = format!(
        "# {id}: ~ deep - shallow * shoal S sea entry . sand , grass : damp ; fertile ^ rock T tree = road E land entry\n"
    );
    for row in g {
        out.extend(row);
        out.push('\n');
    }
    out
}
