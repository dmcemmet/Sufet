//! What the player can do, and what the interface can show.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Menu,
    /// The choice of a campaign.
    Voyages,
    Chart,
    Free,
    Briefing,
    City,
    /// The maps that the player has made.
    Maps,
    /// The map editor.
    Atelier,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Overview,
    Labour,
    People,
    Treasury,
    Trade,
    Routes,
    Voyages,
    Heroes,
    Gods,
    Army,
    Stores,
    Messages,
    /// The city month by month.
    Years,
    Help,
}

/// What to do with a nation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Affair {
    Trade,
    Give,
    Ask,
    War,
}

/// Windows that stop the clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dialog {
    Pause,
    Save,
    Load,
    /// A name for the map in the editor.
    KeepMap,
    Options,
    Keys,
    /// What the buttons of a controller do.
    Pad,
    Codex,
    /// The game broke the last time it ran.
    Crashed,
    Credits,
    /// A newer version of the game.
    Update,
    /// A new stage of the mission, and what it is about.
    Stage,
    /// The king offers to lend silver.
    Loan,
    /// Somebody asks for goods, or asks again: the number among the demands of the mission.
    Asked(u16),
    Won,
    Lost,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Tool {
    Road,
    Avenue,
    Bridge,
    Clear,
    Gate,
    Build(String),
    /// Choose where a company should stand.
    Muster(u16),
}

/// Everything a control can do.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Act {
    #[default]
    Nothing,
    Update(Errand),
    /// Open or close the list of the box with this key.
    List(String),
    /// Build what a finger has put on the land, or put it away.
    Place(bool),
    /// Closer to the middle of the view, or farther away.
    Zoom(i32),
    Go(Screen),
    /// To the chart of a campaign, by its id.
    Voyage(String),
    /// Take the loan on offer, or turn it down.
    Loan(bool),
    /// Send what was asked for, and close the window.
    Grant(usize),
    Open(Page),
    Dialog(Dialog),
    Back,
    Tool(Tool),
    Shelf(Category),
    Partner(usize),
    Leaf(usize),
    Affair(Affair),
    /// Pick or drop a company for a campaign.
    Pick(u16),
    /// The scale of the next festival.
    Rite(Scale),
    Views,
    View(Overlay),
    Speed(usize),
    Do(Command),
    Center(Pos),
    Brief(String),
    Shape(Wish),
    Settle,
    Start,
    SaveAs(String),
    LoadFrom(String),
    Delete(String),
    Minimap,
    Deselect,
    Set(Settings),
    /// Wait for a new key for this order.
    Ask(&'static str),
    /// All keys as they were, or with the view on W, A, S and D.
    UsualKeys(bool),
    /// Show one of the layouts of a controller.
    PadSheet(usize),
    AllYears(bool),
    /// The trade page: foods, or everything else.
    Sort(Sort),
    /// The list of a part of the codex, and one leaf of it.
    Codex(data::codex::Part),
    Read(String),
    /// Another leaf that this one names.
    Follow(String),
    /// The buildings of a kind, in the codex.
    Volume(Category),
    PlayOn,
    LeaveCity,
    // The map editor, and the maps made with it.
    Ground(Ground),
    Width(i16),
    Pour,
    Shores,
    /// Back or forward by one stroke.
    Turn(bool),
    /// Bare land of this size.
    NewMap(usize),
    /// Change the map on the page of free play.
    EditSketch,
    EditMap(String),
    PlayMap(String),
    DeleteMap(String),
    PlayBench,
    LeaveBench,
    // Writing a name.
    Write,
    Letter(char),
    Erase,
    SaveText,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Left,
    Middle,
    Right,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Input {
    /// Real pixels.
    Move(i32, i32),
    Down(Button),
    Up(Button),
    /// A wheel or two fingers: lines, or exact pixels. Positive is right and down.
    Scroll {
        x: f32,
        y: f32,
        exact: bool,
    },
    /// Two fingers spreading apart, as a part of the present size.
    Pinch(f32),
    /// Lower-case names: "a", "left", "space", "escape", "f5", "+".
    Key(String, bool),
    /// What a keyboard writes, for fields.
    Text(String),
    Pad(PadButton, bool),
    /// From -1 to 1. Positive is right and down.
    Stick(Stick, f32, f32),
    /// The thumb on a touchpad of a Steam Deck, like a stick; none if it is lifted.
    Thumb(Hand, Option<(f32, f32)>),
    /// That touchpad is pressed, or let go.
    Squeeze(Hand, bool),
    /// A finger on the screen, by its number, in real pixels.
    Touch(u64, i32, i32, Finger),
    Resize(i32, i32),
}

/// Sounds the host should play.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Click,
    Road,
    Build,
    Clear,
    Deny,
    Coin,
    Fire,
    Crash,
    Ship,
    News,
    /// Raiders are coming.
    Horn,
    /// A god, a feast or a finished stage.
    Bell,
    Won,
    Lost,
    /// A beast.
    Roar,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub tick: u64,
    pub text: String,
    pub at: Option<Pos>,
    pub bad: bool,
    /// Seconds left on screen.
    #[serde(skip)]
    pub left: f32,
}

/// A free city being planned.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Wish {
    pub plan: data::mapgen::Plan,
    pub money: i32,
    pub lively: bool,
    /// Whether beasts of legend come, one after another.
    pub beasts: bool,
}

/// The page of free play: what is wished for, and the land that it gives.
pub struct Free {
    pub wish: Wish,
    pub(crate) map: Option<TileMap>,
    /// A map of the player's own to play on instead: its name and its text.
    pub(crate) own: Option<(String, String)>,
}
