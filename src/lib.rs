#[allow(dead_code)]
mod deckard_workflows {
    use super::{deckard_schedules, deckard_todo, deckard_workbook_board};
    include!(concat!(env!("OUT_DIR"), "/package.rs"));
}

#[allow(dead_code)]
mod deckard_schedules {
    include!(concat!(env!("OUT_DIR"), "/deckard_schedules.rs"));
}

#[allow(dead_code)]
mod deckard_todo {
    include!(concat!(env!("OUT_DIR"), "/deckard_todo.rs"));
}

#[allow(dead_code)]
mod deckard_workbook_board {
    include!(concat!(env!("OUT_DIR"), "/deckard_workbook_board.rs"));
}

#[cfg(feature = "reactor")]
mod backup;
#[cfg(feature = "reactor")]
mod cap;
#[cfg(feature = "reactor")]
mod choices;
#[cfg(feature = "reactor")]
mod clean;
#[cfg(feature = "reactor")]
mod clock;
#[cfg(feature = "reactor")]
mod conditions;
mod draft;
#[cfg(feature = "reactor")]
mod drafting;
#[cfg(feature = "folds")]
mod folds;
#[cfg(feature = "reactor")]
mod guard;
mod limits;
#[cfg(feature = "folds")]
mod page;
#[cfg(feature = "reactor")]
mod prompting;
#[cfg(feature = "reactor")]
mod reactor;
#[cfg(feature = "reactor")]
mod routes;
#[cfg(feature = "reactor")]
mod run;
#[cfg(feature = "reactor")]
mod scheduling;
#[cfg(feature = "reactor")]
mod template;
mod time;
mod triggers;
mod words;

#[cfg(feature = "folds")]
mozaic_fold::fold!(folds::Workflows, deckard_workflows);
#[cfg(feature = "reactor")]
mozaic_reactor::reactor!(reactor::Keeper, deckard_workflows);
