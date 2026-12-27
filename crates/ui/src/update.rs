//! Newer versions of the game: the question to the player, and how far it is. The
//! host looks, fetches and puts in place; see `crates/app/src/update.rs`.
use crate::*;
use scene::Style;
use words::{t, tr};

#[derive(Clone, PartialEq, Debug, Default)]
pub enum Update {
    #[default]
    Unknown,
    Looking,
    /// This is the newest version.
    Newest,
    /// There is a newer one: its number.
    Ready(String),
    /// Parts of a hundred.
    Loading(i32),
    /// It is here, and only has to take the place of this one.
    Fetched(String),
    Failed(Trouble),
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trouble {
    /// GitHub cannot be reached, or does not answer as expected.
    Silence,
    /// The folder of the game cannot be written to.
    Locked,
    /// macOS runs the game from a hidden place until it has been moved.
    Moved,
    /// What came is not what was promised, or does not run here.
    Broken,
}
/// What the host is asked to do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Errand {
    Look,
    Fetch,
    /// Take the place of this version, and start.
    Place,
}

impl Game {
    /// The host tells how it goes.
    pub fn updated(&mut self, u: Update) {
        // Now there is another question: to start again, or to play on.
        if matches!(u, Update::Fetched(_)) {
            self.offered = self.dialog == Some(Dialog::Update);
        }
        self.update = u;
    }
    pub(crate) fn errand(&mut self, e: Errand) {
        match e {
            Errand::Look => self.update = Update::Looking,
            Errand::Fetch => self.update = Update::Loading(0),
            Errand::Place => self.keep_all(),
        }
        self.errand = Some(e);
        self.dialog = Some(Dialog::Update);
        self.offered = true;
    }
    /// A newer version is offered once, in the main menu and never over a city. One that
    /// the player has asked for is told of there too, as soon as the hands are free.
    pub(crate) fn offer_update(&mut self) {
        let free = self.page.is_none() && self.tool.is_none() && !self.ptr.down && !self.touching();
        let now = match self.update {
            Update::Ready(_) => self.screen == Screen::Menu,
            Update::Fetched(_) => self.screen == Screen::Menu || self.screen == Screen::City && free,
            _ => false,
        };
        if now && !self.offered && self.dialog.is_none() {
            (self.offered, self.dialog) = (true, Some(Dialog::Update));
        }
    }

    pub(crate) fn update_page<'a>(&self) -> (Node<'a>, Vec<Node<'a>>) {
        let own = env!("CARGO_PKG_VERSION");
        let say = |text: String| words(Style::Body, INK, text);
        let known = |text: &'static str| say(tr(text).into_owned());
        let go = |label: &'static str, e: Errand| button(label, Act::Update(e), "update:go").wide(200).tall(34);
        let back = |label: &'static str| button(label, Act::Back, "dialog:back").wide(140).tall(34);
        let ask = |body, act| (body, vec![back("Not now"), spring(), act]);
        match &self.update {
            Update::Unknown | Update::Looking => (known("Asking GitHub for the newest version…"), vec![back("Back")]),
            Update::Newest => (say(t!("You have the newest version, {own}.", own)), vec![back("Back")]),
            Update::Ready(new) => {
                let body = vec![
                    say(t!("Version {new} is here. You have {own}. Do you want to install it?", new, own)),
                    words(
                        Style::Small,
                        FADED,
                        "The game downloads it, and then asks you before it starts again. Your saves stay.",
                    ),
                ];
                ask(col(body).gap(8), go("Install", Errand::Fetch))
            }
            Update::Loading(part) => {
                let part = *part;
                let bar = col(vec![known("Downloading the new version…"), bar(part, GREEN)]);
                (bar.gap(10), vec![back("Hide")])
            }
            Update::Fetched(new) => {
                let text = t!("Version {new} is ready. Do you want to start the game again now?", new);
                let mut body = vec![say(text)];
                if self.screen != Screen::Menu {
                    body.push(words(Style::Small, FADED, "What you are building now is saved first."));
                }
                body.push(words(
                    Style::Small,
                    FADED,
                    "If you play on, the new version is there the next time you start the game.",
                ));
                (col(body).gap(8), vec![back("Play on"), spring(), go("Start again", Errand::Place)])
            }
            Update::Failed(why) => {
                let text = match why {
                    Trouble::Silence => "GitHub cannot be reached at the moment. Try again later.",
                    Trouble::Locked => {
                        "The new version cannot be put in place: this folder cannot be written to. Move the game to a folder of your own, or download the new version yourself."
                    }
                    Trouble::Moved => {
                        "macOS does not let the game be replaced where it is now. Move Sufet to the Applications folder, start it from there and try again."
                    }
                    Trouble::Broken => {
                        "The download is damaged or does not run on this computer. Nothing has been changed."
                    }
                };
                let page = words(Style::Small, FADED, "All versions: github.com/dmcemmet/Sufet/releases");
                (col(vec![known(text), page]).gap(8), vec![back("Back"), spring(), go("Try again", Errand::Look)])
            }
        }
    }
}
