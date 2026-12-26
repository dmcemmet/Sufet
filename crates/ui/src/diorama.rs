//! Little scenes from the life of a city, for the pages of the codex. Each is a
//! small world of its own, drawn and moved like the city itself, so that no picture
//! has to be kept for it.
//!
//! A scene is some lines of text. Besides those of `World::settle_line`:
//!
//! ```text
//! of dock                      a dock with all that belongs around it
//! land T 4 4 6 3               six by three tiles of a ground, by its letter on a map
//! street 17 5 20               a road southward
//! avenue 5 20 9                a road with trees, eastward
//! gate 12 20                   a gatepost on a road
//! finished 17 17               a monument as it will be
//! burning 17 17                a house on fire
//! month 8                      the month it begins in; 1 is January
//! meet 18 18                   let it live until somebody from this building is near
//! run 300                      let it live for so many ticks before anybody looks
//! walker raider 14 20 3        somebody who stands there, looking one of eight ways
//! walker cart 14 20 1 oil      with goods
//! herd deer 17 14              wild animals
//! far                          a view from further away
//! look 18 18                   the middle of the picture
//! ```
// words: none
use crate::*;
use scene::*;
use sim::*;

/// Tiles along each side.
const SIDE: i16 = 38;
/// Where the thing that a page is about stands.
const AT: i16 = 18;
/// A scene begins again before its people go hungry.
const LONGEST: u64 = TICKS_PER_YEAR / 2;

pub struct Diorama {
    pub(crate) world: World,
    cam: Pos,
    /// Somebody stands for the picture who would not stay, so nothing moves.
    still: bool,
    /// Seen from further away.
    far: bool,
    lines: Vec<String>,
    since: u64,
    acc: f32,
}

impl Diorama {
    pub fn new(defs: &Defs, scenario: Scenario, lines: &[String]) -> Result<Diorama, String> {
        let map = TileMap::parse(&format!("{}\n", ",".repeat(SIDE as usize)).repeat(SIDE as usize))?;
        let mut scenario = scenario;
        (scenario.goals, scenario.raids, scenario.demands) = (vec![], vec![], vec![]);
        (scenario.stages, scenario.markets, scenario.lively, scenario.peace) = (vec![], vec![], false, false);
        let mut d = Diorama {
            world: World::new(defs, scenario, map, 1),
            cam: pos(AT + 1, AT + 1),
            still: false,
            far: false,
            lines: lines.to_vec(),
            since: 0,
            acc: 0.0,
        };
        // One in spring, when most things can be seen at work.
        d.world.tick = 3 * TICKS_PER_MONTH;
        for line in lines {
            match line.strip_prefix("of ") {
                Some(kind) => around(defs, kind).iter().try_for_each(|l| d.line(defs, l))?,
                None => d.line(defs, line)?,
            }
        }
        d.world.rebuild(defs);
        d.world.events.clear();
        d.since = d.world.tick;
        Ok(d)
    }

    fn line(&mut self, defs: &Defs, text: &str) -> Result<(), String> {
        self.read(defs, text).ok_or(format!("cannot stage '{text}'"))
    }
    fn read(&mut self, defs: &Defs, text: &str) -> Option<()> {
        let w = &mut self.world;
        let words: Vec<&str> = text.split_whitespace().collect();
        let n = |i: usize| words.get(i)?.parse::<i16>().ok();
        let standing = |w: &World, x: usize| w.map.building[w.map.i(pos(n(x)?, n(x + 1)?))];
        match *words.first()? {
            "land" => {
                let ground = Ground::from_letter(words[1].chars().next()?)?;
                let (x, y, wide, long) = (n(2)?, n(3)?, n(4)?, n(5)?);
                for i in 0..wide * long {
                    w.map.put(pos(x + i % wide, y + i / wide), ground);
                }
            }
            kind @ ("street" | "avenue") => {
                for i in 0..n(3)? {
                    let p = if kind == "street" { pos(n(1)?, n(2)? + i) } else { pos(n(1)? + i, n(2)?) };
                    let i = w.map.i(p);
                    (w.map.road[i], w.map.tree[i], w.map.avenue[i]) = (true, false, kind == "avenue");
                }
            }
            "gate" => {
                let i = w.map.i(pos(n(1)?, n(2)?));
                w.map.gate[i] = true;
            }
            "finished" => {
                let b = standing(w, 1).and_then(|id| w.buildings.get_mut(id))?;
                let Kind::Monument { stages, .. } = &defs.b(b.def).kind else { return None };
                b.stage = stages.len() as u8;
            }
            "burning" => {
                let b = standing(w, 1).and_then(|id| w.buildings.get_mut(id))?;
                b.burning = 20;
            }
            "month" => w.tick = (n(1)? as u64 - 1) * TICKS_PER_MONTH,
            "run" => {
                w.rebuild(defs);
                (0..n(1)?).for_each(|_| w.step(defs));
            }
            "walker" => {
                let load = words.get(5).and_then(|g| Good::named(g));
                self.still |= w.pose(words[1], pos(n(2)?, n(3)?), n(4)? as u8, load)?;
            }
            "meet" => {
                w.rebuild(defs);
                let (id, at) = (standing(w, 1)?, pos(n(1)?, n(2)?));
                let near = |p: Pos| (1..=4).contains(&(p.x - at.x).abs().max((p.y - at.y).abs()));
                for tick in 0..1500 {
                    w.step(defs);
                    let out = |x: &Walker| x.home == Some(id) && near(x.tile) && x.tile != x.next;
                    if tick > 90 && w.walkers.iter().any(|(_, x)| out(x)) {
                        break;
                    }
                }
            }
            "herd" => {
                let kind = [Species::Gazelle, Species::Deer, Species::Boar]
                    .into_iter()
                    .find(|k| k.label().eq_ignore_ascii_case(words[1]))?;
                let home = pos(n(2)?, n(3)?);
                let spots = [(0, 0), (2, -1), (-1, 1), (1, 2), (-2, -1)];
                let head = |(i, (x, y)): (usize, (i16, i16))| Head {
                    tile: pos(home.x + x, home.y + y),
                    next: pos(home.x + x, home.y + y),
                    prog: 0,
                    facing: (i * 3 % 8) as u8,
                    wait: 100,
                    mood: Mood::Grazing,
                    path: vec![],
                };
                let heads = spots.into_iter().enumerate().map(head).collect();
                w.wild.herds.push(Herd { kind, home, heads });
            }
            "far" => self.far = true,
            "look" => self.cam = pos(n(1)?, n(2)?),
            _ => return w.settle_line(defs, text),
        }
        Some(())
    }

    /// Life goes on while somebody looks.
    pub fn update(&mut self, defs: &Defs, dt: f32) {
        if self.still {
            return;
        }
        self.acc += dt * 20.0;
        while self.acc >= 1.0 {
            self.acc -= 1.0;
            self.world.step(defs);
        }
        self.world.events.clear();
        if self.world.tick > self.since + LONGEST
            && let Ok(again) = Diorama::new(defs, self.world.scenario.clone(), &self.lines)
        {
            *self = again;
        }
    }

    pub fn draw(&self, pen: &mut Pen, defs: &Defs, r: Rect, time: f32) {
        pen.p.frame("inset", r);
        let r = r.inset(6);
        pen.within(r, |pen| {
            let k = pen.p.scale;
            let mut cam = Camera::at(self.cam, (k as usize).min(2) - self.far as usize);
            // The camera looks at the middle of the screen, and the picture lies elsewhere.
            let (w, h) = pen.p.list.size;
            let zoomed = 128.0 / cam.tile_width() as f64;
            cam.x -= ((r.x + r.w / 2) * k - w / 2) as f64 * zoomed;
            cam.y -= ((r.y + r.h / 2) * k - h / 2) as f64 * zoomed;
            let marks = Marks::default();
            let view = View {
                world: &self.world,
                defs,
                cam,
                overlay: Overlay::None,
                time,
                between: if self.still { 0.0 } else { self.acc.min(1.0) },
                marks: &marks,
                weather: false,
                light: false,
                safe: false,
            };
            view.draw(pen.p.list, pen.p.assets);
        });
    }
}

/// A building with the ground it needs, a street, neighbours who work in it, and
/// something in store.
fn around(defs: &Defs, kind: &str) -> Vec<String> {
    let Some(d) = defs.find(kind).map(|i| &defs.buildings[i]) else { return vec![format!("no building {kind}")] };
    let s = d.size;
    let (end, next) = (AT + s, AT + s + 1);
    let mut lines = vec![];
    let mut say = |l: String| lines.push(l);
    let shore = d.site == Site::Shore;
    match d.site {
        Site::Shore => {
            say(format!("land - 0 {} {SIDE} {}", end - 1, SIDE - end + 1));
            say(format!("land ~ 0 {} {SIDE} {}", end + 3, SIDE - end - 3));
            say(format!("land * {} {} 2 2", AT - 3, end + 1));
            say(format!("land . 0 {} {SIDE} 1", end - 2));
        }
        Site::Rock | Site::Copper | Site::Iron | Site::Silver => {
            say(format!("land ^ {} {} {} {}", AT - 4, AT - 4, s + 4, s + 4));
            let ore = match d.site {
                Site::Copper => 'c',
                Site::Iron => 'i',
                Site::Silver => 's',
                _ => '^',
            };
            say(format!("land {ore} {} {} {} {}", AT - 1, AT - 2, s, s + 1));
        }
        Site::Trees => {
            say(format!("land T {} {} {} 3", AT - 5, AT - 4, s + 5));
            say(format!("land T {} {} 3 {}", AT - 4, AT - 2, s + 1));
        }
        Site::Clay => say(format!("land k {} {} {} {}", AT - 2, AT - 2, s + 2, s + 2)),
        Site::Fertile => say(format!("land ; {} {} {} {}", AT - 4, AT - 4, s + 4, s + 4)),
        Site::Groundwater => say(format!("land : {} {} {} {}", AT - 3, AT - 3, s + 4, s + 4)),
        Site::Land => {}
    }
    // The way in front, or behind the shore, and the street on the right.
    let way = if shore { AT - 1 } else { end };
    say(format!("road 3 {way} {}", SIDE - 6));
    say(format!("street {end} 3 {}", if shore { AT + s - 5 } else { SIDE - 6 }));
    // Homes out of sight, whose people do the work, and a few within it.
    let home = |x: i16, y: i16, tier: i32, people: i32| {
        format!(
            "house {x} {y} tier={tier} people={people} fish=300 barley=300 pottery=60 oil=60 cloth=60 faith=90 healer=90 sweet=90 music=90"
        )
    };
    for x in [4, 6, 8, 10] {
        say(home(x, way - 2, 5, 26));
        if !shore {
            say(home(x, way + 1, 4, 20));
        }
    }
    for y in [4, 6, 8] {
        say(home(next, y, 5, 26));
        say(home(end - 2, y, 5, 26));
    }
    if d.site != Site::Groundwater {
        say(format!("land : {} 12 1 1", next + 3));
        say(format!("well {} 12", next + 3));
    }
    let behind = if shore { AT - 4 } else { AT - 1 };
    say(home(next, behind, 5, 26));
    say(home(next, behind - 2, 6, 30));
    if !shore {
        // Low things in front, which hide nothing.
        for (i, x) in (AT - 3..end).enumerate() {
            say(format!("{} {x} {}", ["garden", "palms", "garden"][i % 3], end + 1));
        }
        say(format!("house {next} {next} tier=5 people=20 fish=300 barley=300 pottery=60 faith=90"));
    }
    let own = |fill: String| format!("{kind} {AT} {AT}{fill}");
    let mut fill = String::new();
    match &d.kind {
        Kind::House => {
            fill = if d.elite {
                " tier=11 people=18 fish=200 barley=200 figs=100 pottery=60 oil=60".into()
            } else {
                " tier=6 people=30 fish=200 pottery=60".into()
            }
        }
        Kind::Store { food: true, .. } => fill = " barley=900 fish=500 figs=300".into(),
        Kind::Store { .. } => fill = " pottery=800 oil=600 cedar=700 cloth=300".into(),
        Kind::Dock { .. } => fill = " pottery=800 oil=800 cedar=400".into(),
        Kind::Bazaar { fine: false, .. } => fill = " fish=300 barley=300 pottery=100 oil=100".into(),
        Kind::Bazaar { .. } => fill = " pottery=100 oil=100 cloth=100 bronze=100 purple=50".into(),
        Kind::Producer { inputs, .. } => {
            fill = inputs.iter().map(|(g, _)| format!(" {}=300", format!("{g:?}").to_lowercase())).collect()
        }
        Kind::Mint { input: (g, _), .. } => fill = format!(" {}=300", format!("{g:?}").to_lowercase()),
        Kind::Shipyard { needs, .. } => {
            fill = needs.iter().map(|(g, n)| format!(" {}={n}", format!("{g:?}").to_lowercase())).collect()
        }
        Kind::Barracks => fill = " weapons=300".into(),
        _ => {}
    }
    say(own(fill));
    match &d.kind {
        Kind::Monument { .. } => say(format!("finished {AT} {AT}")),
        // A row of them.
        Kind::Decor if s == 1 => (1..4).for_each(|i| say(format!("{kind} {} {AT}", AT - i * 2))),
        Kind::Wall => {
            (3..7).for_each(|i| say(format!("wall {} {AT}", AT - i)));
            say(format!("tower {} {}", AT - 2, AT - 1));
        }
        Kind::Tower { .. } => {
            (1..7).for_each(|i| say(format!("wall {} {}", AT - i, AT + 1)));
            (2..5).for_each(|i| say(format!("wall {} {}", AT + 1, AT - i)));
        }
        _ => {}
    }
    if let Kind::Producer { harvest: Some(m), .. } = &d.kind {
        // In the month of the harvest, when the field is full.
        say(format!("month {}", m + 1));
        say("run 100".into());
    } else {
        say(format!("meet {AT} {AT}"));
    }
    // Tall ones reach far up, and a row of small ones to the left.
    let (left, up) = (matches!(d.kind, Kind::Decor | Kind::Wall) && s == 1, s >= 4 && d.site != Site::Rock);
    say(format!("look {} {}", AT + s / 2 - (left || up) as i16, AT + s / 2 - up as i16));
    lines
}
