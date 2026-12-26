# Translating

The game speaks English and Polish. Choose under *Options*; on the first run it
follows the language of the computer. The Polish was written by the same author
as the rest of the game and has not been proofread by a native speaker.

English is the source: each English text is its own key. The translations are in
`data/words/pl.po`, a plain gettext file that any PO editor opens.

    cargo run --release -p xtask -- words   # collect new texts, drop old ones
    cargo test --profile trial -p words -p ui -p xtask  # check the result

## Values inside a text

| Written | Becomes |
|---|---|
| `{n}` | A number, or a text which is itself translated |
| `{good:low}` | The same with a small first letter, for the middle of a sentence |
| `{n\|day\|days}` | The word that suits the number `n` |

Polish has three number forms, for 1, for 2 to 4 and for 5 or more:
`{n|dzień|dni|dni}`. The rules for each language are in `crates/words/src/lib.rs`.

Nouns are not declined. Where Polish would need another case, word the sentence
so that the noun can stay in the nominative: "Zbiory: {good:low}", not
"Zebrano {good}".

## Style and terms

- Plain, short sentences. What a mission asks for must be clear without the story.
- A building, a page or a good is called in every text what its own button calls it.
- Pages have capitals in English ("the Trade page"); in Polish "strona handlu",
  "strona świata", "strona wojska", "strona ludności", "strona bohaterów".
- Food is counted in measures (*miary*), other goods in loads (*ładunki*).
- Polish must fit any player: no "zrobiłeś", no "pan" or "pani".
- Quotation marks are “ ” in English and „ ” in Polish.
- Greek and Punic names have their Polish forms: Melkart, Tasos, Joppa, Liksus,
  Buthoe, Tarszisz. The country is Iberia; only the codex, which speaks from
  today, says Hiszpania.
- Soldiers serve in companies (*kompanie*), and corn is always "grain".

- The codex speaks plainly: what a building needs, what it gives, what goes wrong.
  The lines of a `scene` in `codex.ron` and `guide.ron` are not texts.

## What the tests check

- Every text in the source is translated, and none is left over.
- Values and paragraphs match, and every plural has its forms.
- Every screen of every mission is drawn in every language at the smallest
  window, 1024×720. No text may leave its panel or button, or cover another.
- No text on those screens is missing from the catalogue.

They cannot judge style.

## Adding a language

1. Add it to `Lang` in `crates/words/src/lib.rs`, with its code, name, plural
   rule and way of writing numbers.
2. Copy `pl.po`, empty the translations, and fill them in.
3. Add letters that English and Polish lack to `EXTRA` in
   `crates/scene/src/assets.rs`.
