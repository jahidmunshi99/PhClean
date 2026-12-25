//! Collects the results of one test program and prints them as a Markdown table.

#[derive(Clone, Copy, PartialEq)]
pub enum Outcome {
    Pass,
    Fail,
    Note,
    NotRun,
}

pub struct Report {
    title: String,
    rows: Vec<(Outcome, String, String)>,
}

impl Report {
    pub fn new(title: impl Into<String>) -> Report {
        Report { title: title.into(), rows: Vec::new() }
    }

    pub fn add(&mut self, outcome: Outcome, case: impl Into<String>, result: impl Into<String>) {
        let (case, result) = (case.into(), result.into());
        eprintln!("{} {case}: {result}", label(outcome));
        self.rows.push((outcome, case, result));
    }

    /// `ok` decides between PASS and FAIL.
    pub fn check(&mut self, ok: bool, case: impl Into<String>, result: impl Into<String>) {
        self.add(if ok { Outcome::Pass } else { Outcome::Fail }, case, result);
    }

    pub fn note(&mut self, case: impl Into<String>, result: impl Into<String>) {
        self.add(Outcome::Note, case, result);
    }

    pub fn not_run(&mut self, case: impl Into<String>, why: impl Into<String>) {
        self.add(Outcome::NotRun, case, why);
    }

    /// Prints the table and returns if nothing failed.
    pub fn finish(self) -> bool {
        let clean = |s: &str| s.escape_debug().to_string().replace("\\\"", "\"").replace("\\'", "'").replace('|', "\\|");
        println!("### {}\n\n| Result | Case | Observed |\n|---|---|---|", self.title);
        for (outcome, case, result) in &self.rows {
            println!("| {} | {} | {} |", label(*outcome), clean(case), clean(result));
        }
        println!();
        self.rows.iter().all(|r| r.0 != Outcome::Fail)
    }
}

fn label(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Pass => "PASS",
        Outcome::Fail => "**FAIL**",
        Outcome::Note => "note",
        Outcome::NotRun => "not run",
    }
}
