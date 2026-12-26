//! What can be written behind the name of the program.
use std::ffi::OsString;
use std::path::PathBuf;

const HELP: &str = "A Phoenician city builder

Usage: sufet [OPTIONS]

Options:
      --software     Draw with the processor instead of the graphics card
      --data <DIR>   Keep saves and settings in this directory
      --game <DIR>   Play another game: a folder with the files that docs/ENGINE.md describes
      --check        Load the game, paint one picture without a window, and stop
      --update       Install the newest version first, if there is one
      --silent       Do not open a sound device
  -h, --help         Print this
  -V, --version      Print the version";

#[derive(Debug, Default, PartialEq)]
pub struct Args {
    pub software: bool,
    pub data: Option<PathBuf>,
    pub game: Option<PathBuf>,
    pub check: bool,
    pub update: bool,
    pub silent: bool,
}

/// Why there is nothing to play.
#[derive(Debug, PartialEq)]
pub enum Stop {
    /// It was only asked a question.
    Say(String),
    Wrong(String),
}

impl Args {
    /// Read the words after the program's own name.
    pub fn read(words: impl IntoIterator<Item = impl Into<OsString>>) -> Result<Args, Stop> {
        let (mut args, mut words) = (Args::default(), words.into_iter().map(Into::into));
        while let Some(word) = words.next() {
            // A folder may follow after a space or an equals sign.
            let text = word.to_string_lossy();
            let (name, joined) = match text.split_once('=') {
                Some((n, v)) => (n, Some(OsString::from(v))),
                None => (&*text, None),
            };
            let folder = match name {
                "--data" => &mut args.data,
                "--game" => &mut args.game,
                _ if joined.is_some() => return Err(Stop::Wrong(format!("unknown option {text}"))),
                "--software" => {
                    args.software = true;
                    continue;
                }
                "--check" => {
                    args.check = true;
                    continue;
                }
                "--update" => {
                    args.update = true;
                    continue;
                }
                "--silent" => {
                    args.silent = true;
                    continue;
                }
                "-h" | "--help" => return Err(Stop::Say(HELP.into())),
                "-V" | "--version" => return Err(Stop::Say(concat!("sufet ", env!("CARGO_PKG_VERSION")).into())),
                _ => return Err(Stop::Wrong(format!("unknown option {text}"))),
            };
            let given = joined.or_else(|| words.next()).filter(|v| !v.is_empty());
            *folder = Some(given.ok_or_else(|| Stop::Wrong(format!("{name} needs a folder")))?.into());
        }
        Ok(args)
    }
    /// What this program was started with. A question is answered at once.
    pub fn given() -> Args {
        Args::read(std::env::args_os().skip(1)).unwrap_or_else(|stop| match stop {
            Stop::Say(text) => {
                println!("{text}");
                std::process::exit(0)
            }
            Stop::Wrong(text) => {
                eprintln!("{text}\n\n{HELP}");
                std::process::exit(2)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_are_read() {
        assert_eq!(Args::read([] as [&str; 0]), Ok(Args::default()));
        let all = Args::read(["--software", "--data", "a b", "--game=c=d", "--check", "--silent"]).unwrap();
        let want = Args {
            software: true,
            data: Some("a b".into()),
            game: Some("c=d".into()),
            check: true,
            silent: true,
            update: false,
        };
        assert_eq!(all, want);
    }
    #[test]
    fn questions_are_answered_and_mistakes_refused() {
        let said = |w: &str| match Args::read([w]) {
            Err(Stop::Say(t)) => t,
            other => panic!("{other:?}"),
        };
        assert!(said("--version").ends_with(env!("CARGO_PKG_VERSION")));
        for option in ["--software", "--data", "--game", "--check", "--silent"] {
            assert!(said("-h").contains(option));
        }
        for wrong in ["--sofware", "city", "--check=yes", "--data", "--data="] {
            assert!(matches!(Args::read([wrong]), Err(Stop::Wrong(_))), "{wrong}");
        }
    }
}
