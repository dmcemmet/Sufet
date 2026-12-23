# SHOFET: Cities of the Purple Sea

A city builder in the tradition of *Caesar III*, *Pharaoh* and *Zeus*, set in
the Phoenician cities and their colonies. Written in Rust for Linux, macOS and
Windows. The title is a working title.

![A town of five hundred people at Sarepta](docs/screenshots/city.jpg)

**Status: playable prototype.** You can lay streets, house and feed settlers,
give them water, safety, faith and music, run workshops, store goods and sell
them by sea. There is a campaign of five missions, free play on generated maps,
saving and loading, music and sound. Gods, empires, war and your own ships are
designed but not built. The [roadmap](docs/ROADMAP.md) says exactly what is done.

## Play

Install [Rust](https://rustup.rs). On Debian or Ubuntu also run
`sudo apt install pkg-config libasound2-dev libdbus-1-dev`. Then:

    cargo run --release -p app

Without a usable graphics card, add `-- --software`. New players should start
with *Begin the voyage*; the [player's guide](docs/PLAYING.md) explains the rest.

## Look around

| | |
|---|---|
| ![Main menu](docs/screenshots/menu.jpg) Main menu | ![Campaign map](docs/screenshots/campaign.jpg) Campaign map |
| ![A street close by](docs/screenshots/street.jpg) A street, at the closest zoom | ![Asking a house what it wants](docs/screenshots/house.jpg) Any house tells you what it wants |
| ![Trade](docs/screenshots/trade.jpg) The trade advisor | ![People and mood](docs/screenshots/people.jpg) Who lives here, and what moves their mood |
| ![Water overlay](docs/screenshots/water.jpg) Where the water reaches | ![Desirability overlay](docs/screenshots/appeal.jpg) Where people like to live |
| ![Free play](docs/screenshots/free_play.jpg) Free play: six kinds of land, four sizes | ![Carthage](docs/screenshots/carthage.jpg) Carthage, built by the computer player |

Every picture was taken by `docs/screenshots/make.sh`, without a window.

## Work on it

    cargo test --release --workspace        # all tests, a few seconds once built
    cargo run --release -p harness -- check # validate data files and maps
    cargo run --release -p harness -- steward --scenario sarepta

| Document | Contents |
|---|---|
| [Player's guide](docs/PLAYING.md) | How to play, keys, and why people come or leave |
| [Game design](docs/GAME_DESIGN.md) | The whole intended game, and how the prototype differs |
| [How the originals worked](docs/ORIGINALS.md) | Walkers, mood, economy and storage in the Sierra games, with sources |
| [Campaign](docs/CAMPAIGN.md) | The missions and the history behind them |
| [Technical design](docs/TECHNICAL_DESIGN.md) | How the code is built, and the rules it keeps |
| [Test harness](docs/HARNESS.md) | Scripts, screenshots, metrics and the computer player |
| [Assets](docs/ASSETS.md) | How every picture and sound is made from source |
| [Roadmap](docs/ROADMAP.md) | What is done and what comes next |

## Licence

[MIT](LICENSE), for code, pictures, sound and text. The two typefaces are under
the SIL Open Font License, kept beside them in `assets/fonts`.

This project is not connected with Sierra, Impressions Games or their owners.
It contains nothing taken from their games.
