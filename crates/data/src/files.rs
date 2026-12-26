//! The files of our own game, built into the program.
// words: none

/// A list of names and texts, from a folder below `data`.
macro_rules! texts {
    ($folder:literal, $end:literal: $($name:literal)*) => {
        &[$(($name, include_str!(concat!("../../../data/", $folder, $name, $end)))),*]
    };
}
pub(crate) type Texts = &'static [(&'static str, &'static str)];

#[rustfmt::skip]
pub(crate) const RULES: Texts = texts!("", ".ron":
    "buildings" "houses" "rules" "partners" "ventures" "heroes" "voices" "scenarios" "tales" "campaigns" "codex" "guide"
);
#[rustfmt::skip]
pub(crate) const MAPS: Texts = texts!("maps/", ".txt":
    "ugarit" "kinneret" "joppa" "olbia" "bouthoe" "shiqmona" "kommos" "myriandos" "memphis" "delos" "sarepta"
    "tyre" "gadir" "tyre_siege" "carthage_war" "arwad" "byblos" "kition" "carthage" "sidon" "rhodes" "thera"
    "thasos" "thebes" "old_tyre" "paphos" "utica" "byrsa" "sulky" "motya" "ybusim" "lixus" "akko" "dor" "tripolis"
    "tyre_alexander" "lilybaeum" "new_carthage" "carthage_sufet" "carthage_last" "sandbox"
);
/// What stands when a mission begins.
#[rustfmt::skip]
pub(crate) const TOWNS: Texts = texts!("towns/", ".txt":
    "delos" "tyre" "tyre_siege" "sidon" "carthage_war" "utica" "akko" "dor" "tripolis" "tyre_alexander"
    "lilybaeum" "carthage_sufet" "carthage_last"
);
