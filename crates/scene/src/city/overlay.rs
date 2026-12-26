//! The views of the city: what the ground and the buildings show besides themselves.
use super::*;

/// What the ground shows besides itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Overlay {
    #[default]
    None,
    Water,
    Food,
    Beauty,
    Stench,
    Culture,
    Fire,
    Damage,
    Crime,
    Health,
    Faith,
    Mood,
    Tax,
    Workers,
    Problems,
}

impl Overlay {
    pub const ALL: [Overlay; 15] = [
        Overlay::None,
        Overlay::Water,
        Overlay::Food,
        Overlay::Beauty,
        Overlay::Stench,
        Overlay::Culture,
        Overlay::Fire,
        Overlay::Damage,
        Overlay::Crime,
        Overlay::Health,
        Overlay::Faith,
        Overlay::Mood,
        Overlay::Tax,
        Overlay::Workers,
        Overlay::Problems,
    ];
    /// Its picture, its name, and what its colours and columns mean.
    fn about(self) -> [&'static str; 3] {
        match self {
            Overlay::None => ["city", "City", "The city as it is."],
            Overlay::Water => {
                ["water", "Water", "Blue ground is near a well. Damp grass hides groundwater. Columns: sweet water."]
            }
            Overlay::Food => ["food", "Food", "Columns show food in the larder. Red is hungry."],
            Overlay::Beauty => ["beauty", "Desirability", "Green ground is pleasant; red ground is not."],
            Overlay::Stench => [
                "stench",
                "Stench",
                "Brown air stinks. The wind carries it from dyeworks, smelters and murex landings.",
            ],
            Overlay::Culture => ["culture", "Culture", "Columns: how many of the four kinds of culture have visited."],
            Overlay::Fire => ["fire", "Fire risk", "Taller columns are nearer to catching fire."],
            Overlay::Damage => ["damage", "Collapse risk", "Taller columns are nearer to collapse."],
            Overlay::Crime => ["crime", "Crime", "Taller columns are nearer to theft."],
            Overlay::Health => ["health", "Health", "Taller columns are nearer to fever."],
            Overlay::Faith => ["faith", "Faith", "Shaded ground is near a shrine. Columns: visits by a priestess."],
            Overlay::Mood => ["mood_good", "Mood", "Green households are content; red ones are angry."],
            Overlay::Tax => ["tax", "Tax collection", "Columns show tax waiting for the clerk."],
            Overlay::Workers => ["labour", "Workers", "Columns show the share of posts filled."],
            Overlay::Problems => ["problems", "Problems", "Only buildings with something wrong."],
        }
    }
    pub fn mark(self) -> &'static str {
        self.about()[0]
    }
    pub fn label(self) -> &'static str {
        self.about()[1]
    }
    /// What the colours and columns mean; `safe` for colours that everybody can tell apart.
    pub fn legend(self, safe: bool) -> &'static str {
        match self {
            Overlay::Food if safe => "Columns show food in the larder. Orange is hungry.",
            Overlay::Beauty if safe => "Blue ground is pleasant; orange ground is not.",
            Overlay::Mood if safe => "Blue households are content; orange ones are angry.",
            _ => self.about()[2],
        }
    }
}

/// The colours of a column as risk rises from 0 to 100, after paints of the time:
/// malachite, ochre and madder. Or blue through a pale grey to orange, which also
/// differ in brightness.
pub(super) fn heat(v: i32, safe: bool) -> Rgba {
    let v = v.clamp(0, 100);
    let [low, middle, high]: [[i32; 3]; 3] = if safe {
        [[38, 96, 190], [226, 222, 206], [226, 98, 12]]
    } else {
        [[104, 172, 130], [236, 186, 92], [204, 62, 46]]
    };
    let (a, b, t) = if v < 50 { (low, middle, v) } else { (middle, high, v - 50) };
    let mix = |i: usize| (a[i] + (b[i] - a[i]) * t / 50) as u8;
    [mix(0), mix(1), mix(2), 255]
}

/// How a building is drawn in a view: clearly and in the colour of its state, or
/// as a shade of itself if the view has nothing to say about it.
pub(super) fn seen(state: Option<Rgba>) -> Rgba {
    state.map_or([255, 255, 255, 51], |[r, g, b, _]| [r, g, b, 204])
}

/// The drums of a column that shows a hundred percent.
pub(super) const DRUMS: i32 = 8;
impl View<'_> {
    /// In an overlay, the height (0 to 100) of the column on a building, and the
    /// colour of both, if the view is about it at all. `None` draws it as it is.
    pub(super) fn columns(&self, b: &Building) -> Option<(i32, Option<Rgba>)> {
        let d = self.defs.b(b.def);
        let h = b.house.as_ref().filter(|h| h.people > 0);
        let heat = |v: i32| heat(v, self.safe);
        let good = |v: i32| heat(100 - v);
        let risk = |v: i32| Some((v * 100 / RISK_FULL, Some(heat(v * 100 / RISK_FULL))));
        let service = |s: Service| h.map(|h| h.services[s.i()] as i32 * 100 / self.defs.rules.service_days as i32);
        let flat = Some((0, None));
        let keep = |yes: bool| if yes { None } else { flat };
        match self.overlay {
            Overlay::None => None,
            Overlay::Water => match service(Service::Sweet) {
                Some(v) => Some((v, Some([92, 158, 214, 255]))),
                None => keep(d.category == Category::Water),
            },
            Overlay::Food => match h {
                Some(h) => {
                    let have: i32 = Good::ALL.iter().filter(|g| g.is_food()).map(|g| h.stock[g.i()]).sum();
                    let v = (have * 100 / h.people.max(1)).min(100);
                    Some(if h.hungry { (20, Some(heat(100))) } else { (v, Some(good(v))) })
                }
                None => keep(d.category == Category::Food || d.id == "granary" || d.id == "bazaar"),
            },
            Overlay::Beauty => keep(d.category == Category::Beauty || d.category == Category::Faith),
            Overlay::Stench => keep(d.stench > 0),
            Overlay::Culture => match h {
                Some(h) => Some((h.culture() as i32 * 25, Some([206, 132, 88, 255]))),
                None => keep(d.category == Category::Culture),
            },
            Overlay::Fire => {
                if matches!(d.kind, Kind::Watch { .. }) {
                    None
                } else {
                    risk(b.fire)
                }
            }
            Overlay::Damage => {
                if matches!(d.kind, Kind::Mason { .. }) {
                    None
                } else {
                    risk(b.damage)
                }
            }
            Overlay::Crime => match h {
                Some(h) => risk(h.crime),
                None => keep(matches!(d.kind, Kind::Watch { .. })),
            },
            Overlay::Health => match h {
                Some(h) => risk(if h.ill > 0 { RISK_FULL } else { h.sickness }),
                None => keep(d.id == "healer"),
            },
            Overlay::Faith => match service(Service::Faith) {
                Some(v) => Some((v, Some([176, 116, 186, 255]))),
                None => keep(d.category == Category::Faith),
            },
            Overlay::Mood => match h {
                Some(h) => Some(((h.mood + 100) / 2, Some(good((h.mood + 50).clamp(0, 100))))),
                None => flat,
            },
            Overlay::Tax => match h {
                Some(h) => Some(((h.tax_due / 20).min(100), Some([240, 200, 80, 255]))),
                None => keep(matches!(d.kind, Kind::Tax { .. })),
            },
            Overlay::Workers => {
                if d.workers == 0 {
                    return flat;
                }
                let v = b.workers * 100 / d.workers;
                Some((v, Some(good(v))))
            }
            Overlay::Problems => {
                let id = self.world.map.building_at(b.at)?;
                keep(self.world.explain(self.defs, id).iter().any(Reason::is_problem))
            }
        }
    }

    /// A column that stands in the middle of a building.
    pub(super) fn column(&self, list: &mut DrawList, a: &Assets, b: &Building, height: i32, c: Rgba) {
        let z = self.cam.zoom;
        let m = b.size as f32 / 2.0;
        let (x, y) = self.cam.project(list.size, b.at.x as f32 + m, b.at.y as f32 + m);
        // As the sprites are drawn: see `meters.rs` of the art tool.
        let (base, drum) = (8 >> (2 - z), 12 >> (2 - z));
        let drums = (height.min(100) * DRUMS + 99) / 100;
        let mut put = |name: &str, up: i32, tint: Rgba| {
            let Some((s, shadow)) = a.shaded(z, name) else { return };
            if let Some(shadow) = shadow.filter(|_| up == 0) {
                list.sprite(shadow, x, y, WHITE);
            }
            list.sprite(s, x, y - up, tint);
        };
        put("meter/base", 0, WHITE);
        for i in 0..drums {
            put("meter/drum", base + i * drum, c);
        }
        put("meter/capital", base + drums * drum, WHITE);
    }
}
