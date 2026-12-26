# The engine

SUFET is one game made with an engine for walker-based city builders. This page
says which parts are the engine, how to lay out a screen, and how to make
another game with it.

## What is engine and what is game

| Part | Engine | Game |
|---|---|---|
| Rules | `sim`: map, roads, walkers, housing, labour, stores, trade, war | `data/*.ron`: every building, house, price, neighbour and mission |
| Maps | `data::mapgen`, `data::survey` | `data/maps/*.txt` |
| Pictures | `scene`, `raster`, `gpu`; the ray tracer in `art/src/trace.rs` | the models in `art` |
| Widgets | `kit`: layout, controls, scrolling | `ui`: the screens |
| Words | `words` | `data/words/*.po` |
| Testing | `harness`: scripts, pictures, the computer player | `tests/scenarios` |

`kit` never names anything from this game. What a control does is a type that
the game supplies (`Act` in ours).

## Making another game

A game is a folder:

```
buildings.ron  houses.ron  rules.ron  partners.ron  ventures.ron  voices.ron  scenarios.ron
campaigns.ron                sets of missions on a chart; may be left out
codex.ron                    pages of history; may be left out
guide.ron                    pages on buildings and rules; may be left out
heroes.ron                   heroes and the beasts they slay; may be left out
maps/<scenario id>.txt
towns/<scenario id>.txt      only for missions that begin with a town
```

Play it with `cargo run --release -- --game <folder>`. All files are read
and checked first: a missing map, an unknown building or a good that nobody
makes is reported by name before the game begins. The formats are those of our
own files in [`data/`](../data), which are commented.

[`examples/nile`](../examples/nile) is a complete, very small one: a village on
the Nile with ten buildings, three kinds of house and one neighbour. The test
`tools/harness/tests/engine.rs` lets the computer player win it.

What data cannot change yet:

- **Goods, gods, services and kinds of walkers** are lists in `sim`
  (`simple_enum!`). A building can use any of them, but a new one needs a line of
  code and a picture.
- **Sounds** are a list too (`Noise`); a building may name any of them.
- **Pictures are found by the id of a building.** Use an id that has a model, or
  add a model in `tools/art` and run `cargo run --release -p xtask -- art`.
- **The menu's title and the two charts** are ours. A game with a `campaigns.ron`
  can lay out its own campaigns on them. Without one it starts from its scenarios,
  and from free play if it has one called `sandbox`.

## Laying out a screen

A screen is a tree of nodes. It says what belongs together, never where it goes.

```rust
let rates = table(vec![
    row(vec![
        line(Style::Bold, INK, "Tax"),
        stepper("9%", less, more, "tax").wide(200),
        words(Style::Small, FADED, "76 shekels wait to be collected."),
    ]),
]);
Sheet { title: "Treasury".into(), wide: 764, tall: 480, body: rates, foot: vec![] }.put(pen, area);
```

| Node | What it does |
|---|---|
| `line`, `words` | One line; a paragraph that wraps |
| `button`, `sign`, `mark`, `slot`, `stepper` | Controls, with `.tip()`, `.on()`, `.able()` |
| `slide`, `tick`, `combo` | An amount as a bar, a switch, and a box that opens a list; `pick_list` draws that list above all else |
| `row` | Side by side. Goes on below when there is no room |
| `col` | One below another |
| `grid(n, …)` | Cells of one width, in as many of `n` columns as fit |
| `table` | Rows whose cells share columns |
| `scroll` | Shows a part of something high; wheel, fingers or bar move it |
| `spring`, `space` | Room that is left over; room of a fixed size |
| `paint` | A box to draw in by hand: maps, charts |
| `Sheet` | A paper with a title and a foot, as large as its content needs |

Each node knows its natural width (`wish`), the least that shows all of it
(`least`) and its height at a given width (`high`). From this follow the rules:

1. Room that is left goes to nodes with `.grow(n)`, in proportion.
2. If there is too little, paragraphs wrap first, then rows and grids break, then
   text is set in the smaller face.
3. A sheet grows to the least width of its content, and scrolls if it is higher
   than the screen.
4. Only when even that fails is a line cut short. It then ends in "…" and shows
   the whole text as a tip.

So a longer translation makes a column wider and nobody has to move anything.
Two tests guard it: `kit` lays out 1,500 random trees at four widths each and
checks that nothing is cut, overlaps or leaves its box, and `ui` opens every
screen of the game in every language in four sizes of window.
