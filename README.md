# SUFET: Cities of the Purple Dye

A city builder in the tradition of *Caesar III*, *Pharaoh* and *Zeus*, set in
the Phoenician cities and their colonies. Written in Rust for Linux, macOS and
Windows. The title is a working title.

> **This game is vibe coded.** An AI, Claude by Anthropic, wrote the code, drew the
> pictures, made the music and sounds, and wrote the texts and these documents. A
> person had the idea, chose the direction, looked at the results and asked for
> changes. Tests and a computer player check that it works, but expect rough edges.

![A town of five hundred people at Sarepta](docs/screenshots/city.jpg)

**Status: playable prototype.** You can lay streets, house and feed settlers,
give them water, safety, faith and music, run workshops, store goods and sell
them by sea. You can mine and smelt copper, iron and silver, dye cloth purple,
raise temples, great monuments and royal tombs, hold festivals, build your own
ships, found colonies, sail for Ophir or around Africa, and befriend, serve or
fight twenty-five nations, each with its own wares, wants and opinion of you.
You can call heroes, send them on quests and have them fight the beasts of legend. There are eight
campaigns with forty missions, told in parts that open new buildings as they go, free
play on generated maps, a map editor, saving and loading, music and sound, in
**English and Polish**. It plays with mouse and keyboard, a controller, a touchscreen or a Steam
Deck. A computer player has tried every mission; few people have, so tell us where the
balance is off. The [roadmap](docs/ROADMAP.md) says
exactly what is done.

## Play

### Download

Get the file for your system from the
**[releases page](https://github.com/dmcemmet/Sufet/releases)**, about 55 MB
(100 to 200 MB up to version 0.3.0). The one for macOS serves both kinds of Mac. Look
under *Assets*; the number in the name is the version. Nothing else has to be installed.

| System | File | How to start |
|---|---|---|
| Windows | `sufet-…-windows.zip` | Unpack it and run `sufet.exe`. If a blue window appears, choose *More info*, then *Run anyway*. |
| macOS 11 or later | `sufet-…-macos.zip` | Unpack it, move *Sufet* to Applications and open it. macOS refuses the first time: go to *System Settings → Privacy & Security* and choose *Open Anyway*. |
| Linux | `sufet-…-linux.tar.gz` | Unpack it and run `./sufet`. |
| Steam Deck | `sufet-…-linux.tar.gz` | In Desktop Mode, unpack it and run `./install_on_steamos.sh`. The game appears in your Steam library under *Non-Steam*. |

Windows and macOS ask because the program is not signed. `SHA256SUMS.txt`, beside the
downloads, lets you check that a file arrived whole. If the window stays black or does
not open, start the game with `--software`.

### First steps

Start with *Campaigns*: the first missions teach the game. The
[player's guide](docs/PLAYING.md) explains the rest, and there is a page about
[controllers and the Steam Deck](docs/CONTROLLER.md).

### From source

Install [Rust](https://rustup.rs). On Debian or Ubuntu also run
`sudo apt install pkg-config libasound2-dev libdbus-1-dev libudev-dev`. Then:

    cargo run --release

Without a usable graphics card, add `-- --software`.

## Look around

| | |
|---|---|
| ![Main menu](docs/screenshots/menu.jpg) Main menu | ![Campaigns](docs/screenshots/campaigns.jpg) Campaigns |
| ![A street close by](docs/screenshots/street.jpg) A street, at the closest zoom | ![Asking a house what it wants](docs/screenshots/house.jpg) Any house tells you what it wants |
| ![Trade](docs/screenshots/trade.jpg) The trade advisor | ![People and mood](docs/screenshots/people.jpg) Who lives here, and what moves their mood |
| ![Water overlay](docs/screenshots/water.jpg) Where the water reaches: columns show how well each house is served | ![Desirability overlay](docs/screenshots/appeal.jpg) Where people like to live |
| ![The known world](docs/screenshots/world.jpg) The world: trade, gifts, requests and war | ![The gods](docs/screenshots/gods.jpg) The gods, after Phoenician reliefs, and their blessings |
| ![An Egyptian fleet lands](docs/screenshots/landing.jpg) An Egyptian fleet lands by the ship sheds * | ![The army](docs/screenshots/army.jpg) The army |
| ![A quarter with every kind of building](docs/screenshots/quarter.jpg) Every kind of building in one quarter * | ![Polish](docs/screenshots/polish.jpg) The same game in Polish |
| ![A grand festival](docs/screenshots/festival.jpg) A grand festival, and a street of the arts * | ![A ferry](docs/screenshots/ferry.jpg) A ferry between two shores * |
| ![Voyages](docs/screenshots/voyages.jpg) Voyages and colonies * | ![Tyre](docs/screenshots/tyre.jpg) Tyre on its island, built by the computer player |
| ![Free play](docs/screenshots/free_play.jpg) Free play: six kinds of land in many forms, six sizes | ![Sidon](docs/screenshots/sidon.jpg) Sidon, built by the computer player |
| ![Iolaos and Litan](docs/screenshots/litan.jpg) Iolaos meets Litan of the seven heads | ![The page of heroes](docs/screenshots/heroes.jpg) What a hero asks for |
| ![Hunters](docs/screenshots/hunt.jpg) Hunters and a herd near Ugarit | ![A luxury market](docs/screenshots/luxury.jpg) A luxury market among great houses * |
| ![Clothiers](docs/screenshots/clothing.jpg) Flax in flower, and the workshops for linen, robes and wool * | ![Memphis](docs/screenshots/memphis.jpg) Memphis on the Nile, built by the computer player |
| ![An evening](docs/screenshots/evening.jpg) An evening at the end of summer, and storks on their way south | ![The codex](docs/screenshots/codex.jpg) The codex: how everything works, and the history behind it |
| ![A Steam Deck](docs/screenshots/deck.jpg) With a controller, at the size of a Steam Deck | ![The map editor](docs/screenshots/editor.jpg) The map editor |
| ![The controller](docs/screenshots/controller.jpg) What every button does, in the options | ![The covers for a Steam library](assets/steam/wide.jpg) The game in a Steam library |
| ![Carthage from afar](docs/screenshots/carthage_far.jpg) Carthage from afar | ![Carthage](docs/screenshots/carthage.jpg) Carthage, built by the computer player |

Every picture was taken by `docs/screenshots/make.sh`, without a window.
\* Arranged by hand to show the art; the city was not played. The world, gods,
army and Polish pictures come from the same arranged city.

## Work on it

    cargo test --profile trial --workspace  # all tests, half a minute once built
    cargo run --release -p harness -- check # validate data files and maps
    cargo run --release -p harness -- steward --scenario sarepta
    cargo build --profile dist              # the game as players download it

The game is in `crates/`. What makes its art and tries it is in `tools/`, and none
of that goes into the game.

| Document | Contents |
|---|---|
| [Player's guide](docs/PLAYING.md) | How to play, keys, and why people come or leave |
| [Game design](docs/GAME_DESIGN.md) | The whole intended game, and how the prototype differs |
| [How the originals worked](docs/ORIGINALS.md) | Walkers, mood, economy and storage in the Sierra games, with sources |
| [Campaign](docs/CAMPAIGN.md) | The missions and the history behind them |
| [Technical design](docs/TECHNICAL_DESIGN.md) | How the code is built, and the rules it keeps |
| [Engine](docs/ENGINE.md) | How screens lay themselves out, and how to make another game with this engine |
| [Test harness](docs/HARNESS.md) | Scripts, screenshots, metrics and the computer player |
| [Assets](docs/ASSETS.md) | How every picture and sound is made from source |
| [Translating](docs/TRANSLATING.md) | How to improve the Polish or add a language |
| [Roadmap](docs/ROADMAP.md) | What is done and what comes next |

## Licence

[MIT](LICENSE), for code, pictures, sound and text. The three typefaces are under
the SIL Open Font License, kept beside them in `assets/fonts`.

This project is not connected with Sierra, Impressions Games or their owners.
It contains nothing taken from their games.
