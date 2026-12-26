//! Which files the app works with. The build decides, and nothing can change it later.
//!
//! | Build | Files | Can move or remove |
//! |---|---|---|
//! | `checked` | made up | only the made-up ones |
//! | `checked` with "look" | real | nothing: the fence in `phclean-clean` is part of the program |
//! | `release` | real | what the user confirms |

#[cfg(debug_assertions)]
use crate::practice::Practice;
use crate::types::{Failure, Mode, Reply};
use phclean_clean::Engine;
use phclean_clean::trash::SystemBin;
use phclean_platform::{Places, is_administrator};
use phclean_safety::Policy;
#[cfg(debug_assertions)]
use phclean_testkit::Area;

pub enum Computer {
    /// Removes its files when it is dropped.
    #[cfg(debug_assertions)]
    Practice(Box<Practice>),
    /// The marked folder holds PhClean's own notes for as long as the program runs.
    #[cfg(debug_assertions)]
    Look(Area),
    #[cfg(not(debug_assertions))]
    Real,
}

impl Computer {
    #[cfg(debug_assertions)]
    pub fn look() -> Reply<Computer> {
        Area::new(None).map(Computer::Look).map_err(|e| Failure { code: "NO_OWN_FOLDER".into(), detail: e.kind().to_string() })
    }

    pub fn mode(&self) -> Mode {
        match self {
            #[cfg(debug_assertions)]
            Computer::Practice(_) => Mode::Practice,
            #[cfg(debug_assertions)]
            Computer::Look(_) => Mode::Look,
            #[cfg(not(debug_assertions))]
            Computer::Real => Mode::Real,
        }
    }

    pub(crate) fn engine(&self) -> Reply<Engine> {
        let places = || Places::of_this_user().ok_or(Failure::new("HOME_UNKNOWN"));
        let real = |places: Places| -> Reply<Engine> {
            let policy = Policy::new(&places, is_administrator());
            let bin = Box::new(SystemBin::new(&places));
            Ok(Engine::open(places, policy, bin)?)
        };
        match self {
            #[cfg(debug_assertions)]
            Computer::Practice(p) => p.engine(),
            #[cfg(debug_assertions)]
            Computer::Look(area) => real(Places { own: area.root().join("PhClean"), ..places()? }),
            #[cfg(not(debug_assertions))]
            Computer::Real => real(places()?),
        }
    }
}

#[cfg(debug_assertions)]
impl From<Practice> for Computer {
    fn from(p: Practice) -> Computer {
        Computer::Practice(Box::new(p))
    }
}
