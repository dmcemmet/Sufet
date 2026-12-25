//! The layout, used by a game that is not this one.
use kit::*;
use scene::{Assets, Audit, DrawList};
use std::sync::LazyLock;

static ART: LazyLock<Assets> = LazyLock::new(Assets::load);

/// What the controls of this small game do.
#[derive(Clone, Default, PartialEq, Debug)]
enum Deed {
    #[default]
    Nothing,
    Sail(u32),
}
type Part = Node<'static, Deed>;

/// Draw a node in a box, and return what was drawn and what can be pressed.
fn show(n: &Part, r: Rect, rolls: Rolls) -> (Audit, Vec<Hit<Deed>>, Rolls) {
    let mut list = DrawList::new(2000, 2000);
    let mut p = Painter::new(&mut list, &ART, 1);
    p.audit = Some(Audit::default());
    let mut pen = Pen::new(p, rolls, (-1, -1));
    n.put(&mut pen, r);
    (pen.p.audit.unwrap(), pen.hits, pen.rolls)
}
fn measure<T>(f: impl FnOnce(&Painter) -> T) -> T {
    f(&Painter::new(&mut DrawList::new(8, 8), &ART, 1))
}
fn go(name: &str, n: u32) -> Part {
    button(name, Deed::Sail(n), format!("go{n}"))
}
fn say(t: &str) -> Part {
    line(Style::Body, INK, t)
}

#[test]
fn a_row_shares_its_room_and_goes_on_below_when_there_is_none() {
    let r = row(vec![go("Tyre", 1), spring(), go("Sidon", 2)]);
    let (_, hits, _) = show(&r, rect(0, 0, 400, 28), Rolls::default());
    assert_eq!((hits[0].r.x, hits[1].r.x + hits[1].r.w), (0, 400), "a spring pushes to the far side");
    let r = row((0..6).map(|i| go("Carthage", i)).collect());
    let (all, high) = measure(|p| (r.wish(p), r.high(p, r.wish(p) / 2 - 1)));
    assert_eq!(measure(|p| r.high(p, all)), 28);
    assert_eq!(high, 2 * 28 + 4, "three and three");
}
#[test]
fn a_whole_row_makes_a_grid_take_fewer_columns_and_does_not_break() {
    let long = ["Bread", "Wine", "A healer of the whole quarter", "Oil"];
    let of = |whole: bool| {
        let one = |t: &&str| {
            let r = row(vec![picture("sign/check", 22, 22), line(Style::Small, INK, *t)]).gap(2);
            if whole { r.whole() } else { r }
        };
        grid(4, long.iter().map(one).collect()).gap(4).grow(1)
    };
    let one = measure(|p| p.width(Style::Small, long[2]));
    let high = |g: &Part, w: i32| measure(|p| g.high(p, w));
    // Four times the text, but not the picture.
    let w = 4 * one + 12;
    assert!(high(&of(false), w) > 22 + 4, "the text goes below its picture");
    assert_eq!(high(&of(true), w), 2 * 22 + 4, "three beside each other, and one below");
}
#[test]
fn a_control_that_is_not_able_keeps_its_place_and_does_nothing() {
    let kinds = |able: bool| {
        let all = vec![
            go("Tyre", 1),
            mark("trade", "", Deed::Sail(1), "mark"),
            sign("plus", Deed::Sail(1), "sign"),
            slot("kind/house", Deed::Sail(1), "slot"),
        ];
        let r = row(all.into_iter().map(|n| n.able(able).tip("Why")).collect());
        show(&r, rect(0, 0, 600, 50), Rolls::default()).1
    };
    let (yes, no) = (kinds(true), kinds(false));
    assert_eq!((yes.len(), no.len()), (4, 4));
    for (a, b) in yes.iter().zip(&no) {
        assert_eq!((a.r, &a.key, &a.tip), (b.r, &b.key, &b.tip));
        assert_eq!((&a.act, &b.act), (&Deed::Sail(1), &Deed::Nothing), "{}", a.key);
    }
}
#[test]
fn a_grid_has_as_many_columns_as_fit() {
    let g = grid(4, (0..4).map(|i| go("A long name for a city", i)).collect());
    let xs = |w: i32| {
        let h = measure(|p| g.high(p, w));
        let hits = show(&g, rect(0, 0, w, h), Rolls::default()).1;
        hits.iter().map(|h| h.r.x).collect::<std::collections::BTreeSet<_>>().len()
    };
    let one = measure(|p| go("A long name for a city", 0).wish(p));
    assert_eq!((xs(5 * one), xs(2 * one + 6), xs(one)), (4, 2, 1));
}
#[test]
fn cells_of_a_table_stand_under_each_other() {
    let t = table(vec![
        row(vec![say("Fish"), say("12").right()]),
        row(vec![say("Purple cloth"), say("1,200").right()]),
        say("Across them all"),
    ]);
    let h = measure(|p| t.high(p, 300));
    let (a, ..) = show(&t, rect(0, 0, 300, h), Rolls::default());
    let right = |i: usize| a.texts[i].0.x + a.texts[i].0.w;
    assert_eq!((a.texts[0].0.x, a.texts[2].0.x, right(1)), (0, 0, right(3)));
    assert_eq!(a.texts[4].0.x, 0);
}
#[test]
fn what_is_too_high_scrolls_and_stays_within_reach_of_its_keys() {
    let list = scroll("list", col((0..40).map(|i| go("Ship", i)).collect()));
    let area = rect(10, 10, 200, 100);
    let (_, hits, mut rolls) = show(&list, area, Rolls::default());
    let find = |hits: &[Hit<Deed>], k: &str| hits.iter().find(|h| h.key == k).unwrap().clone();
    assert!(find(&hits, "go0").r.h == 28 && find(&hits, "go39").r.h == 0);
    assert_eq!(find(&hits, "go39").act, Deed::Sail(39));
    assert!(!rolls.wheel((5, 5), 50), "outside");
    assert!(rolls.wheel((50, 50), 1_000_000));
    let (_, hits, rolls) = show(&list, area, rolls.fresh());
    assert_eq!(rolls.at("list"), rolls.seen[0].most);
    let last = find(&hits, "go39").r;
    assert_eq!((last.h, last.y + last.h), (28, area.y + area.h));
    // What fits does not scroll.
    let (_, _, rolls) = show(&scroll("s", go("Ship", 1)), area, Rolls::default());
    assert!(rolls.seen.is_empty());
}
#[test]
fn a_line_is_set_smaller_and_then_cut_and_its_words_are_kept_as_a_tip() {
    let n = say("The daughters of Tyre");
    let (wish, least) = measure(|p| (n.wish(p), n.least(p)));
    assert!(least < wish);
    assert!(show(&n, rect(0, 0, least, 20), Rolls::default()).0.cut.is_empty());
    let (a, hits, _) = show(&n, rect(0, 0, least / 2, 20), Rolls::default());
    assert_eq!((a.cut.len(), hits[0].tip.as_str()), (1, "The daughters of Tyre"));
    assert!(a.texts[0].0.w <= least / 2);
}
#[test]
fn a_sheet_grows_with_its_content_and_never_leaves_the_screen() {
    for (w, h) in [(1024, 720), (1920, 1080)] {
        for n in [1, 5, 200] {
            let mut list = DrawList::new(w, h);
            let p = Painter::new(&mut list, &ART, 1);
            let mut pen = Pen::<Deed>::new(p, Rolls::default(), (0, 0));
            let body = col((0..n).map(|_| say("One more line")).collect());
            let sheet = Sheet { title: "Harbour".into(), wide: 400, tall: 0, body, foot: vec![go("Back", 0)] };
            let r = sheet.put(&mut pen, rect(0, 0, w, h));
            assert!(r.y > 0 && r.y + r.h < h && r.x > 0, "{r:?}");
            assert_eq!(pen.rolls.seen.len(), (n == 200) as usize);
        }
    }
}

/// A tree of parts that looks like chance.
fn grow(seed: &mut u32, deep: usize) -> Part {
    let mut next = |n: u32| {
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (*seed >> 16) % n
    };
    let text: String = "Ships of Tarshish carry silver to the harbours of Tyre and Sidon every spring"
        .split(' ')
        .skip(next(8) as usize)
        .take(1 + next(5) as usize)
        .collect::<Vec<_>>()
        .join(" ");
    let (kind, many) = (next(if deep == 0 { 4 } else { 9 }), 1 + next(5));
    let mut all = |of: &dyn Fn(&mut u32) -> Part| (0..many).map(|_| of(seed)).collect::<Vec<_>>();
    match kind {
        0 | 1 => say(&text),
        2 => words(Style::Small, INK, text),
        3 => button(text, Deed::Nothing, "k"),
        4 | 5 => row(all(&|s| grow(s, deep - 1))),
        6 => col(all(&|s| grow(s, deep - 1))),
        7 => grid(1 + many as usize, all(&|s| grow(s, deep - 1))),
        _ => table(all(&|s| row(vec![grow(s, deep - 1), grow(s, 0), grow(s, 0)]))),
    }
}
#[test]
fn given_its_least_width_or_more_no_tree_cuts_overlaps_or_leaves_its_box() {
    let mut seed = 7;
    for n in 0..1500 {
        let tree = grow(&mut seed, 3);
        let (least, wish) = measure(|p| (tree.least(p), tree.wish(p)));
        for w in [least, (least + wish) / 2, wish, wish + 90] {
            let w = w.max(least);
            let r = rect(5, 5, w, measure(|p| tree.high(p, w)));
            let (a, ..) = show(&tree, r, Rolls::default());
            assert!(a.cut.is_empty(), "{n} at {w}: {:?}", a.cut);
            for (i, (t, s)) in a.texts.iter().enumerate() {
                let inside = t.x >= r.x && t.x + t.w <= r.x + r.w && t.y >= r.y && t.y + t.h <= r.y + r.h;
                assert!(inside, "{n} at {w}: '{s}' {t:?} is outside {r:?}");
                for (u, q) in &a.texts[i + 1..] {
                    let apart = t.x + t.w <= u.x || u.x + u.w <= t.x || t.y + t.h <= u.y || u.y + u.h <= t.y;
                    assert!(apart, "{n} at {w}: '{s}' {t:?} lies on '{q}' {u:?}");
                }
            }
        }
    }
}
/// Where the ink of a node lies: the top and bottom of every letter in it.
fn ink(n: &Part, r: Rect, scale: i32) -> Vec<(i32, i32)> {
    let mut list = DrawList::new(2000, 2000);
    let mut pen = Pen::new(Painter::new(&mut list, &ART, scale), Rolls::default(), (-1, -1));
    n.put(&mut pen, r);
    list.quads.iter().map(|q| (q.dst[1] as i32, (q.dst[1] + q.dst[3]) as i32)).collect()
}
#[test]
fn a_sheet_on_a_low_screen_grows_wider_before_it_scrolls() {
    let text = "Four ships of Sidon lie at the quay with timber and wait for wind. ".repeat(12);
    let roll = |low: bool| {
        let mut list = DrawList::new(2000, 2000);
        let mut pen = Pen::<Deed>::new(Painter::new(&mut list, &ART, 1), Rolls::default(), (-1, -1));
        pen.low = low;
        let sheet =
            Sheet { title: "News".into(), wide: 300, tall: 0, body: words(Style::Body, INK, &text), foot: vec![] };
        let r = sheet.put(&mut pen, rect(0, 0, 900, 260));
        (r.w, pen.rolls.seen.len())
    };
    assert_eq!(roll(false), (300, 1));
    let (wide, rolls) = roll(true);
    assert!(wide > 300 && wide <= 892 && rolls == 0, "{wide}, {rolls}");
}
#[test]
fn letters_of_every_size_stand_level_in_the_middle_of_a_row() {
    for scale in [1, 2] {
        for style in [Style::Small, Style::Body, Style::Bold, Style::Head, Style::Title] {
            let n: Part = row(vec![line(style, INK, "H"), line(Style::Bold, INK, "H")]);
            for (top, foot) in ink(&n, rect(0, 0, 200, 60), scale) {
                let off = top + foot - 60 * scale;
                assert!(off.abs() <= 3, "{style:?} at scale {scale} is {off} half pixels off the middle");
            }
        }
    }
}
#[test]
fn cards_side_by_side_are_equally_high() {
    let card = |n: u32| {
        let lines = (0..=n).map(|_| line(Style::Body, INK, "A ship")).collect();
        col(lines).face("slot").press(Deed::Sail(n), format!("go{n}"), "")
    };
    let g = grid(3, (0..3).map(card).collect());
    let high = measure(|p| g.high(p, 600));
    let hits = show(&g, rect(0, 0, 600, high), Rolls::default()).1;
    assert_eq!(hits.len(), 3);
    assert!(hits.iter().all(|h| (h.r.y, h.r.h) == (0, high)), "{:?}", hits.iter().map(|h| h.r).collect::<Vec<_>>());
}
