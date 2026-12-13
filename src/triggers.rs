#[cfg(feature = "reactor")]
use mozaic_catalog::Extension;

#[cfg(feature = "reactor")]
use crate::deckard_workflows::TriggerDoc;

pub struct Curated {
    pub package: &'static str,
    pub fact: &'static str,
    #[cfg(feature = "reactor")]
    pub fields: &'static [&'static str],
    #[cfg(feature = "reactor")]
    pub text: &'static [&'static str],
}

#[cfg(feature = "reactor")]
pub const TURN_FINISHED: &str = "mozaic:agent/turn-finished";
#[cfg(feature = "reactor")]
pub const BLOCK_FINISHED: &str = "mozaic:terminal/block-finished";
#[cfg(feature = "reactor")]
pub const BRANCH_CHANGED: &str = "mozaic:git/branch-changed";
#[cfg(feature = "reactor")]
pub const SIGNAL_RAISED: &str = "mozaic:attention/signal-raised";
#[cfg(feature = "reactor")]
pub const TODO_ADDED: &str = "deckard:todo/todo-added";
#[cfg(feature = "reactor")]
pub const TODO_DONE: &str = "deckard:todo/todo-done";
#[cfg(feature = "reactor")]
pub const TASK_MOVED: &str = "deckard:workbook-board/task-moved";

pub const CURATED: [Curated; 8] = [
    Curated {
        package: crate::deckard_schedules::PACKAGE,
        fact: "schedule-fired",
        #[cfg(feature = "reactor")]
        fields: &["id", "fire.due", "fire.at", "fire.late"],
        #[cfg(feature = "reactor")]
        text: &[],
    },
    Curated {
        package: mozaic_agent::PACKAGE,
        fact: "turn-finished",
        #[cfg(feature = "reactor")]
        fields: &["turn", "stopReason", "durationMs"],
        #[cfg(feature = "reactor")]
        text: &[],
    },
    Curated {
        package: mozaic_terminal::PACKAGE,
        fact: "block-finished",
        #[cfg(feature = "reactor")]
        fields: &["block", "exitCode", "durationMs", "lines", "dropped"],
        #[cfg(feature = "reactor")]
        text: &[],
    },
    Curated {
        package: mozaic_git::PACKAGE,
        fact: "branch-changed",
        #[cfg(feature = "reactor")]
        fields: &["root", "previous", "current"],
        #[cfg(feature = "reactor")]
        text: &["previous", "current"],
    },
    Curated {
        package: mozaic_attention::PACKAGE,
        fact: "signal-raised",
        #[cfg(feature = "reactor")]
        fields: &["source", "key", "severity", "title", "panel", "workspace"],
        #[cfg(feature = "reactor")]
        text: &["title"],
    },
    Curated {
        package: crate::deckard_todo::PACKAGE,
        fact: "todo-added",
        #[cfg(feature = "reactor")]
        fields: &["todo.id", "todo.text", "todo.due"],
        #[cfg(feature = "reactor")]
        text: &["todo.text"],
    },
    Curated {
        package: crate::deckard_todo::PACKAGE,
        fact: "todo-done",
        #[cfg(feature = "reactor")]
        fields: &["id"],
        #[cfg(feature = "reactor")]
        text: &[],
    },
    Curated {
        package: crate::deckard_workbook_board::PACKAGE,
        fact: "task-moved",
        #[cfg(feature = "reactor")]
        fields: &["root", "id", "from", "to"],
        #[cfg(feature = "reactor")]
        text: &[],
    },
];

impl Curated {
    pub fn kind(&self) -> String {
        format!("{}/{}", self.package, self.fact)
    }
}

#[cfg(feature = "reactor")]
pub fn find(kind: &str) -> Option<&'static Curated> {
    CURATED.iter().find(|curated| curated.kind() == kind)
}

#[cfg(feature = "reactor")]
pub fn offered(installed: &[Extension], curated: &Curated) -> bool {
    installed.iter().any(|extension| {
        extension.pkg == curated.package
            && extension
                .facts
                .iter()
                .any(|offered| offered.name == curated.fact)
    })
}

#[cfg(feature = "reactor")]
pub fn docs(installed: &[Extension]) -> Vec<TriggerDoc> {
    CURATED
        .iter()
        .map(|curated| TriggerDoc {
            r#type: curated.kind(),
            doc: installed
                .iter()
                .filter(|extension| extension.pkg == curated.package)
                .flat_map(|extension| &extension.facts)
                .find(|offered| offered.name == curated.fact)
                .and_then(|offered| offered.doc.clone()),
            fields: curated
                .fields
                .iter()
                .map(|field| (*field).to_owned())
                .collect(),
            text: curated
                .text
                .iter()
                .map(|field| (*field).to_owned())
                .collect(),
            offered: offered(installed, curated),
        })
        .collect()
}

#[cfg(feature = "reactor")]
fn segments(path: &str) -> Vec<String> {
    path.split('.')
        .map(|segment| segment.replace('-', "").to_lowercase())
        .collect()
}

#[cfg(feature = "reactor")]
pub fn names_field(curated: &Curated, path: &str) -> bool {
    let wanted = segments(path);
    path == "stream"
        || curated.fields.iter().any(|field| {
            let field = segments(field);
            field == wanted || (field.len() > 1 && field[..1] == wanted[..])
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_curated_fact_is_found_by_its_type_and_a_made_up_one_is_not() {
        assert_eq!(CURATED.len(), 8);
        for curated in &CURATED {
            assert!(find(&curated.kind()).is_some());
        }
        assert!(find("mozaic:terminal/block-started").is_none());
        assert!(find(BLOCK_FINISHED).is_some());
    }

    #[test]
    fn a_condition_may_name_the_stream_a_field_by_either_spelling_or_a_record_holding_fields() {
        let finished = find(BLOCK_FINISHED).unwrap();
        assert!(names_field(finished, "exitCode"));
        assert!(names_field(finished, "exit-code"));
        assert!(names_field(finished, "stream"));
        assert!(!names_field(finished, "command"));
        let added = find(TODO_ADDED).unwrap();
        assert!(names_field(added, "todo.text"));
        assert!(names_field(added, "todo"));
        assert!(!names_field(added, "todo.nope"));
    }
}
