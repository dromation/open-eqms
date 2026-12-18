//! "Buzz news" of the easy view: a few short lines about what needs attention, taken from the
//! findings of the pages (nothing is invented), and a line of advice that changes from one
//! visit to the next. Read-only: it changes no state.

use crate::scenario::DemoApp;

/// The pages whose findings make the news, most important first.
const SOURCES: [&str; 9] = [
    "pfmea",
    "dfmea",
    "actions",
    "validation",
    "ppap",
    "requirements",
    "claims",
    "pokayoke",
    "reviewschedules",
];

/// Short advice from quality practice, one is shown with the news.
pub const TIPS: [&str; 12] = [
    "Write the failure the way the customer would notice it, not the way the machine reports it.",
    "A rating without a reason is a guess: write down why the occurrence is a 4 and not a 3.",
    "An action with no owner and no date is a wish.",
    "Check that the control can really see the failure it is listed against.",
    "Re-rate a line after its action is done, otherwise the risk list stays old.",
    "One cause per line makes an action easy to follow.",
    "A drawing without a revision cannot be trusted at the next audit.",
    "Compare the Process BOM with the product BOM before the first run.",
    "A lesson that is not written down is learned again, at a price.",
    "Severity 9 or 10 deserves a second pair of eyes, whatever the rest of the rating says.",
    "A poka-yoke that was never verified is only an idea.",
    "Close the review the day it is held, while everyone remembers what was decided.",
];

impl DemoApp {
    /// Up to `limit` lines of news, then a line of advice chosen by `turn`.
    pub fn buzz_news(&mut self, limit: usize, turn: usize) -> Vec<String> {
        let mut news = Vec::new();
        for page in SOURCES {
            if news.len() >= limit {
                break;
            }
            let Ok(built) = self.page(page, None) else {
                continue;
            };
            for finding in built.findings {
                // An empty page only asks to start; that is not news.
                if finding.title.starts_with("no ") || finding.title.starts_with("nothing ") {
                    continue;
                }
                let first = finding
                    .items
                    .first()
                    .map(|item| format!(": {item}"))
                    .unwrap_or_default();
                news.push(format!("{} - {}{first}", built.title, finding.title));
                break;
            }
        }
        news.truncate(limit);
        if news.is_empty() {
            news.push("All quiet: nothing needs attention right now.".to_owned());
        }
        news.push(format!("Tip: {}", TIPS[turn % TIPS.len()]));
        news
    }
}
