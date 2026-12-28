//! Everything that can happen, as the news and the sounds learn of it.
use super::*;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum EventKind {
    Placed {
        kind: String,
    },
    Cleared,
    Settled {
        people: i32,
    },
    Left {
        people: i32,
    },
    Upgraded {
        tier: u8,
    },
    Declined {
        tier: u8,
    },
    Fire {
        kind: String,
    },
    FireOut,
    /// A price has left its usual level, or come back to it.
    MarketTurned {
        good: Good,
        text: String,
        bad: bool,
    },
    MarketSettled {
        good: Good,
    },
    /// The mint has struck silver.
    Minted {
        money: i32,
    },
    BurnedDown,
    Collapsed {
        kind: String,
    },
    Theft {
        money: i32,
    },
    Fever {
        people: i32,
    },
    Harvest {
        good: Good,
        units: i32,
    },
    ShipArrived,
    ShipLeft {
        money: i32,
    },
    Exported {
        good: Good,
        units: i32,
        money: i32,
    },
    Imported {
        good: Good,
        units: i32,
        money: i32,
    },
    TaxPaid {
        money: i32,
    },
    Hungry,
    /// The last inhabitant has left.
    Deserted,
    /// The same, and there is no house for anybody new.
    NoHomes,
    CisternDry,
    NewMonth,
    NewYear,
    Debt,
    Drought,
    Demanded {
        from: String,
        good: Good,
        loads: i32,
    },
    DemandMet {
        from: String,
    },
    DemandFailed {
        from: String,
    },
    CaravanArrived,
    CaravanLeft {
        money: i32,
    },
    RouteOpened {
        partner: String,
    },
    ShipBuilt,
    GalleyBuilt,
    StanceChanged {
        nation: String,
        stance: Stance,
    },
    Revolt {
        nation: String,
    },
    TributePaid {
        nation: String,
        money: i32,
    },
    TributeDue {
        nation: String,
        money: i32,
    },
    AidCame {
        nation: String,
    },
    Battle {
        nation: String,
        won: bool,
        fallen: i32,
    },
    ArmyHome,
    CityFell {
        nation: String,
    },
    SeaFight {
        sunk: i32,
        lost: i32,
    },
    ShipLost,
    Storm,
    /// Ships lie before the harbour; they are gone; our galleys fought them.
    Blockade {
        ships: i32,
    },
    PortOpen,
    Skirmish {
        sunk: i32,
        lost: i32,
    },
    /// How an attack ended, if the city was not taken.
    RaidBeaten,
    Plundered {
        money: i32,
        people: i32,
    },
    ShortOfHands {
        missing: i32,
    },
    Grumbling,
    ColonyFounded {
        nation: String,
    },
    /// Home with something to show, with nothing, or not at all.
    VoyageHome {
        name: String,
        money: i32,
    },
    VoyageVain {
        name: String,
    },
    VoyageLost {
        name: String,
    },
    GamesCalled,
    /// First, second, or 0 for no place.
    GamesHeld {
        art: Art,
        place: u8,
    },
    Quake,
    TombRobbed,
    StageDone {
        kind: String,
    },
    MonumentDone {
        kind: String,
    },
    Blessed {
        god: God,
    },
    Feast {
        god: God,
    },
    CompanyReady,
    RaidSeen {
        from: String,
        men: i32,
    },
    RaidBought {
        from: String,
    },
    RaidLanded {
        from: String,
    },
    Sacked {
        kind: String,
    },
    Breach,
    Fell {
        raider: bool,
    },
    Routed,
    RaidOver,
    /// A beast has come; it has pulled something down; it is dead.
    BeastSeen {
        text: String,
    },
    Ravaged {
        beast: String,
        kind: String,
    },
    BeastSlain {
        beast: String,
        hero: String,
    },
    HeroCame {
        hero: String,
    },
    HeroHurt {
        hero: String,
    },
    HeroLeft {
        hero: String,
    },
    QuestAsked {
        name: String,
        from: String,
    },
    QuestDone {
        text: String,
    },
    Won,
    /// A new part of the mission begins.
    NewStage {
        stage: u8,
    },
    LoanOffered {
        from: String,
        money: i32,
    },
    LoanPart {
        from: String,
        money: i32,
    },
    LoanMissed {
        from: String,
        money: i32,
    },
    LoanRepaid {
        from: String,
    },
    /// A friendly nation sent something unasked.
    PresentCame {
        nation: String,
        good: Good,
        loads: i32,
    },
    Lost,
    /// Somebody still waits for what they asked for.
    DemandWaits {
        from: String,
        good: Good,
        loads: i32,
        months: u64,
    },
    /// The stores have just come to hold all that somebody waits for.
    DemandReady {
        from: String,
        good: Good,
        loads: i32,
    },
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Event {
    pub tick: u64,
    pub at: Option<Pos>,
    #[serde(flatten)]
    pub kind: EventKind,
}
