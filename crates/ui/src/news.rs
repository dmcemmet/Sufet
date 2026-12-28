//! What the player is told when something happens: the text, whether it is bad,
//! and the sound that goes with it.
use crate::game::Cue;
use sim::{Art, Defs, EventKind, LOAD, Stance};
use words::{t, tr};

pub(crate) type News = (String, bool, Cue);

/// `None` for what is not worth a word.
pub(crate) fn news(defs: &Defs, e: &EventKind) -> Option<News> {
    town(defs, e).or_else(|| trade(e)).or_else(|| nations(e)).or_else(|| war(defs, e)).or_else(|| legends(defs, e))
}
fn name<'a>(defs: &'a Defs, id: &str) -> &'a str {
    defs.find(id).map_or("Building", |i| &defs.buildings[i].name)
}

/// Fires, harvests, the weather, and what the people think.
fn town(defs: &Defs, e: &EventKind) -> Option<News> {
    use EventKind::*;
    Some(match e {
        Fire { kind } => (t!("Fire! The {what:low} is burning.", what = name(defs, kind)), true, Cue::Fire),
        BurnedDown => (tr("A building has burned to the ground.").into_owned(), true, Cue::Crash),
        Collapsed { kind } => (
            t!("The {what:low} has collapsed. A mason might have saved it.", what = name(defs, kind)),
            true,
            Cue::Crash,
        ),
        Theft { money } => (t!("Thieves have taken {money} {money|shekel|shekels}.", money), true, Cue::News),
        Fever { people } => (t!("Fever has carried off {people} {people|person|people}.", people), true, Cue::News),
        Harvest { good, units } => {
            (t!("Harvest: {good:low}, {n}.", good = good.label(), n = good.amount(*units)), false, Cue::News)
        }
        Hungry => (tr("People are going hungry.").into_owned(), true, Cue::News),
        Deserted => {
            let text = "Nobody lives here any more. Lower the tax or pay better wages, and new people will come. A city that stays empty for two years is given up.";
            (tr(text).into_owned(), true, Cue::News)
        }
        NoHomes => {
            let text = "Nobody lives here any more, and there is no house to move into. Put out new house plots by a road. A city that stays empty for two years is given up.";
            (tr(text).into_owned(), true, Cue::News)
        }
        CisternDry => (tr("A cistern has run dry.").into_owned(), true, Cue::News),
        Debt => (
            tr("The treasury is deep in debt. A year of this, and another will govern here.").into_owned(),
            true,
            Cue::News,
        ),
        LoanPart { from, money } => {
            (t!("{from}: {money} {money|shekel|shekels} of the loan paid back.", from, money), false, Cue::Coin)
        }
        LoanMissed { from, money } => (
            t!(
                "{from}: a payment of {money} {money|shekel|shekels} is due, and the treasury cannot pay it. They will ask again in half a year.",
                from,
                money
            ),
            true,
            Cue::News,
        ),
        LoanRepaid { from } => (t!("{from}: the loan is paid back in full.", from), false, Cue::Coin),
        Drought => (tr("The rains have failed. Look to your cisterns.").into_owned(), true, Cue::News),
        StageDone { kind } => {
            (t!("Another stage of the {what:low} is finished.", what = name(defs, kind)), false, Cue::Bell)
        }
        MonumentDone { kind } => (t!("The {what:low} is finished!", what = name(defs, kind)), false, Cue::Won),
        Blessed { god } => (t!("{god} smiles on the city.", god = god.label()), false, Cue::Bell),
        Feast { god } => (t!("The city keeps the feast of {god}.", god = god.label()), false, Cue::Bell),
        Quake => (tr("The ground shakes! Weak walls are coming down.").into_owned(), true, Cue::Crash),
        TombRobbed => (tr("Robbers have opened the royal tomb, curse or no curse.").into_owned(), true, Cue::Crash),
        ShortOfHands { missing } => (
            t!("{missing} {missing|post is|posts are} empty. Every trade works with fewer hands.", missing),
            true,
            Cue::News,
        ),
        Grumbling => (
            tr("The people grumble. They work less, and the angriest are leaving. See the People page.").into_owned(),
            true,
            Cue::News,
        ),
        _ => return None,
    })
}
/// Merchants at the gate of a city that has set nothing to sell or to buy.
pub(crate) fn in_vain(e: &EventKind) -> Option<String> {
    let come = matches!(e, EventKind::ShipArrived | EventKind::CaravanArrived);
    let text =
        "Merchants have come, but there is nothing to trade. Choose on the Trade page what to sell and what to buy.";
    come.then(|| tr(text).into_owned())
}
/// Ships, caravans, and what others ask for.
fn trade(e: &EventKind) -> Option<News> {
    use EventKind::*;
    Some(match e {
        ShipArrived => (tr("A merchant ship has reached the dock. The crew trades by itself, as you have set on the Trade page.").into_owned(), false, Cue::Ship),
        CaravanArrived => (tr("A caravan has come to a storehouse. The merchants trade by themselves, as you have set on the Trade page.").into_owned(), false, Cue::News),
        ShipLeft { money } | CaravanLeft { money } if *money > 0 => {
            (t!("The merchants paid {money} {money|shekel|shekels}.", money), false, Cue::Coin)
        }
        Demanded { from, good, loads } => (
            t!("A request from {from}: {good:low}, {n}.", from, good = good.label(), n = good.amount(loads * LOAD)),
            false,
            Cue::News,
        ),
        DemandWaits { from, good, loads, months } => (
            t!(
                "{from} is still waiting: {good:low}, {n}. {months} {months|month|months} left.",
                from,
                good = good.label(),
                n = good.amount(loads * LOAD),
                months
            ),
            *months == 1,
            Cue::News,
        ),
        DemandReady { from, good, loads } => (
            t!(
                "The stores now have what {from} asked for: {good:low}, {n}.",
                from,
                good = good.label(),
                n = good.amount(loads * LOAD)
            ),
            false,
            Cue::News,
        ),
        DemandMet { from } => (t!("{from}: what they asked for has arrived.", from), false, Cue::Coin),
        DemandFailed { from } => (t!("{from}: they waited in vain, and will remember it.", from), true, Cue::News),
        RouteOpened { partner } => (t!("{partner} will trade with us.", partner), false, Cue::Coin),
        MarketTurned { good, text, bad } => {
            (t!("{good}: {text} See the Trade page.", good = tr(good.label()), text = tr(text)), *bad, Cue::News)
        }
        MarketSettled { good } => {
            (t!("{good}: the price is back to what it was.", good = tr(good.label())), false, Cue::News)
        }
        ShipBuilt => (tr("A ship of our own has left the slip. Give it a route.").into_owned(), false, Cue::Ship),
        GalleyBuilt => (tr("A war galley has left the slip.").into_owned(), false, Cue::Ship),
        ShipLost => (tr("One of our ships has not come home.").into_owned(), true, Cue::News),
        Storm => (tr("A storm! Every boat stays in the harbour.").into_owned(), true, Cue::Ship),
        Blockade { ships } => (
            t!(
                "{ships} strange {ships|ship lies|ships lie} before the harbour, and nothing can pass. See the Army page.",
                ships
            ),
            true,
            Cue::Horn,
        ),
        PortOpen => (tr("The strange ships are gone. The harbour is open.").into_owned(), false, Cue::Ship),
        Skirmish { sunk, lost } => (
            t!("Our galleys rowed out: {sunk} of theirs sunk, {lost} of ours lost.", sunk, lost),
            lost > sunk,
            Cue::Ship,
        ),
        _ => return None,
    })
}
/// Other nations, voyages and games.
fn nations(e: &EventKind) -> Option<News> {
    use EventKind::*;
    Some(match e {
        StanceChanged { nation, stance } => {
            let nation = tr(nation);
            let text = match stance {
                Stance::Friend => t!("{nation} is now a friend of the city.", nation),
                Stance::Rival => t!("{nation} is now a rival of the city.", nation),
                Stance::Vassal => t!("{nation} bows to the city, and will pay tribute.", nation),
                Stance::Lord => t!("The city bows to {nation}, and owes tribute.", nation),
                Stance::Distant => return None,
            };
            (text, matches!(stance, Stance::Rival | Stance::Lord), Cue::Horn)
        }
        Revolt { nation } => (t!("{nation} has thrown off our rule!", nation), true, Cue::Horn),
        TributePaid { nation, money } => {
            (t!("Tribute from {nation}: {money} {money|shekel|shekels}.", nation, money), false, Cue::Coin)
        }
        TributeDue { nation, money } => (
            t!("{nation} expects tribute: {money} {money|shekel|shekels}, by midsummer.", nation, money),
            true,
            Cue::News,
        ),
        PresentCame { nation, good, loads } => (
            t!("A present from {nation}: {good:low}, {n}.", nation, good = good.label(), n = good.amount(loads * LOAD)),
            false,
            Cue::Coin,
        ),
        AidCame { nation } => (t!("Soldiers from {nation} have come to our aid.", nation), false, Cue::Horn),
        Battle { nation, won, fallen } => {
            let text = if *won {
                t!("Victory over {nation}! {fallen} {fallen|man|men} fell.", nation, fallen)
            } else {
                t!("Defeat by {nation}. {fallen} {fallen|man|men} fell.", nation, fallen)
            };
            (text, !won, if *won { Cue::Won } else { Cue::Horn })
        }
        ArmyHome => (tr("The army has come home.").into_owned(), false, Cue::Horn),
        CityFell { nation } => (t!("The city has fallen to {nation}! It must pay tribute.", nation), true, Cue::Crash),
        ColonyFounded { nation } => {
            (t!("The settlers have landed. {nation} is ours.", nation = tr(nation)), false, Cue::Won)
        }
        VoyageHome { name, money } => {
            let name = tr(name);
            let text = if *money > 0 {
                t!("{name}: the ship is home, with {money} {money|shekel|shekels} and a story.", name, money)
            } else {
                t!("{name}: the ship is home, with a full hold and a story.", name)
            };
            (text, false, Cue::Ship)
        }
        VoyageVain { name } => (t!("{name}: the ship is home. They found nothing.", name = tr(name)), true, Cue::Ship),
        VoyageLost { name } => (t!("{name}: the ship was never seen again.", name = tr(name)), true, Cue::News),
        GamesCalled => (
            tr("Heralds from Tyre call champions to the games of Melqart at midsummer.").into_owned(),
            false,
            Cue::Horn,
        ),
        GamesHeld { art, place } => {
            let text = match (art, place) {
                (Art::Wrestling, 1) => "Our wrestler has won at the games of Melqart!",
                (Art::Song, 1) => "Our singer has won at the games of Melqart!",
                (_, 2) => "Our champion took the second prize at the games.",
                _ => "Our champion came home from the games with nothing.",
            };
            (tr(text).into_owned(), *place == 0, if *place == 1 { Cue::Won } else { Cue::News })
        }
        _ => return None,
    })
}
/// Raids on the city.
fn war(defs: &Defs, e: &EventKind) -> Option<News> {
    use EventKind::*;
    Some(match e {
        SeaFight { sunk, lost } => (
            t!(
                "Our galleys met the enemy at sea: {sunk} of them drowned, {lost} {lost|galley|galleys} lost.",
                sunk,
                lost
            ),
            *lost > 0,
            Cue::Ship,
        ),
        CompanyReady => (tr("A company stands at full strength.").into_owned(), false, Cue::Horn),
        RaidSeen { from, men } => (
            t!("{from}: {men} {men|man is|men are} gathering against us. See the Army page.", from, men),
            true,
            Cue::Horn,
        ),
        RaidBought { from } => (t!("{from}: they took the silver and went home.", from), false, Cue::Coin),
        RaidLanded { from } => (t!("{from}: they are at the edge of the city!", from), true, Cue::Horn),
        Sacked { kind } => (t!("Raiders have sacked the {what:low}.", what = name(defs, kind)), true, Cue::Crash),
        Breach => (tr("The wall is breached!").into_owned(), true, Cue::Crash),
        Routed => (tr("A company has broken and run.").into_owned(), true, Cue::Horn),
        RaidOver => (tr("The raiders are gone.").into_owned(), false, Cue::Bell),
        RaidBeaten => (
            tr("Half of them are dead, and the rest have run. The attack is beaten off!").into_owned(),
            false,
            Cue::Won,
        ),
        Plundered { money, people } => (
            t!(
                "Nobody stopped the raiders. They took {money} {money|shekel|shekels} and {people} {people|person|people}.",
                money,
                people
            ),
            true,
            Cue::Crash,
        ),
        _ => return None,
    })
}
/// Heroes, quests and beasts.
fn legends(defs: &Defs, e: &EventKind) -> Option<News> {
    use EventKind::*;
    Some(match e {
        BeastSeen { text } => (tr(text).into_owned(), true, Cue::Roar),
        Ravaged { beast, kind } => (
            t!("{beast} has pulled down the {what:low}!", beast = tr(beast), what = name(defs, kind)),
            true,
            Cue::Crash,
        ),
        BeastSlain { beast, hero } => (
            t!("{beast} is dead! They sing of {hero} in every street.", beast = tr(beast), hero = tr(hero)),
            false,
            Cue::Won,
        ),
        HeroCame { hero } => (t!("{hero} has come to live in the city.", hero = tr(hero)), false, Cue::Horn),
        HeroHurt { hero } => (t!("{hero} is wounded, and has to rest for a month.", hero = tr(hero)), true, Cue::News),
        HeroLeft { hero } => (t!("{hero} has no hall here any more, and has left.", hero = tr(hero)), true, Cue::News),
        QuestAsked { name, from } => (
            t!("{name}: a quest for a hero, from {from}. See the Heroes page.", name = tr(name), from = tr(from)),
            false,
            Cue::Horn,
        ),
        QuestDone { text } => (tr(text).into_owned(), false, Cue::Won),
        _ => return None,
    })
}
