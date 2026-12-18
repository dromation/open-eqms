//! The cartoons of the home page: a joke at the cost of the habits that make quality hard. The
//! pictures are the owner's own and are not part of the source; a cartoon is named here by its
//! file (`<image>.png`), and the window shows it when the picture can be found.
//!
//! Every picture has empty speech bubbles on purpose: what the people in it say is written into
//! them by the window, from the lines here. So the words are the application's own text and can
//! be translated. Where a picture has two bubbles, a cartoon with two lines is a dialogue, left
//! one first.
//!
//! Which cartoon is shown is chosen by the window from a number (`cartoon_for(seed)`); nothing
//! here reads a clock or a file.

/// Where an empty bubble of a picture is, as percent of the picture: the room for its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bubble {
    pub x: u8,
    pub y: u8,
    pub width: u8,
    pub height: u8,
}

/// The empty bubbles of a picture, in the order they are spoken; none for an unknown picture.
pub fn bubbles(image: &str) -> &'static [Bubble] {
    match image {
        "alarm" => &[Bubble {
            x: 32,
            y: 6,
            width: 23,
            height: 19,
        }],
        "blame" => &[
            Bubble {
                x: 14,
                y: 10,
                width: 16,
                height: 12,
            },
            Bubble {
                x: 47,
                y: 23,
                width: 28,
                height: 25,
            },
        ],
        "culprit" => &[Bubble {
            x: 34,
            y: 0,
            width: 48,
            height: 14,
        }],
        "despair" => &[Bubble {
            x: 27,
            y: 6,
            width: 50,
            height: 28,
        }],
        "fire" => &[Bubble {
            x: 31,
            y: 25,
            width: 16,
            height: 10,
        }],
        "fire-2" => &[Bubble {
            x: 61,
            y: 29,
            width: 17,
            height: 13,
        }],
        "fire-3" => &[
            Bubble {
                x: 27,
                y: 27,
                width: 38,
                height: 21,
            },
            Bubble {
                x: 73,
                y: 3,
                width: 12,
                height: 10,
            },
        ],
        "healthy-1" => &[Bubble {
            x: 36,
            y: 15,
            width: 40,
            height: 18,
        }],
        "healthy-2" => &[
            Bubble {
                x: 42,
                y: 4,
                width: 44,
                height: 20,
            },
            Bubble {
                x: 9,
                y: 7,
                width: 33,
                height: 24,
            },
        ],
        "hero-1" => &[
            Bubble {
                x: 6,
                y: 7,
                width: 38,
                height: 20,
            },
            Bubble {
                x: 56,
                y: 7,
                width: 36,
                height: 22,
            },
        ],
        "hero-2" => &[
            Bubble {
                x: 8,
                y: 9,
                width: 32,
                height: 22,
            },
            Bubble {
                x: 59,
                y: 10,
                width: 34,
                height: 22,
            },
        ],
        "hero-3" => &[Bubble {
            x: 40,
            y: 9,
            width: 40,
            height: 22,
        }],
        "hero-4" => &[
            Bubble {
                x: 8,
                y: 9,
                width: 34,
                height: 21,
            },
            Bubble {
                x: 59,
                y: 8,
                width: 32,
                height: 22,
            },
        ],
        "idle" => &[
            Bubble {
                x: 10,
                y: 15,
                width: 50,
                height: 22,
            },
            Bubble {
                x: 60,
                y: 23,
                width: 30,
                height: 28,
            },
        ],
        "meeting" => &[
            Bubble {
                x: 34,
                y: 20,
                width: 36,
                height: 18,
            },
            Bubble {
                x: 38,
                y: 50,
                width: 32,
                height: 15,
            },
        ],
        "money" => &[Bubble {
            x: 36,
            y: 13,
            width: 32,
            height: 15,
        }],
        "profit" => &[
            Bubble {
                x: 17,
                y: 6,
                width: 40,
                height: 20,
            },
            Bubble {
                x: 24,
                y: 31,
                width: 13,
                height: 10,
            },
            Bubble {
                x: 56,
                y: 35,
                width: 13,
                height: 10,
            },
            Bubble {
                x: 79,
                y: 33,
                width: 11,
                height: 9,
            },
        ],
        "shouting" => &[Bubble {
            x: 38,
            y: 6,
            width: 26,
            height: 15,
        }],
        "silence-1" => &[
            Bubble {
                x: 15,
                y: 10,
                width: 72,
                height: 38,
            },
            Bubble {
                x: 61,
                y: 47,
                width: 16,
                height: 14,
            },
        ],
        "silence-2" => &[
            Bubble {
                x: 27,
                y: 15,
                width: 50,
                height: 24,
            },
            Bubble {
                x: 16,
                y: 45,
                width: 13,
                height: 7,
            },
            Bubble {
                x: 33,
                y: 51,
                width: 11,
                height: 7,
            },
            Bubble {
                x: 64,
                y: 45,
                width: 16,
                height: 11,
            },
            Bubble {
                x: 75,
                y: 46,
                width: 17,
                height: 13,
            },
        ],
        "workload" => &[
            Bubble {
                x: 16,
                y: 16,
                width: 20,
                height: 13,
            },
            Bubble {
                x: 57,
                y: 9,
                width: 30,
                height: 19,
            },
        ],
        "puppets" => &[
            Bubble {
                x: 4,
                y: 17,
                width: 16,
                height: 15,
            },
            Bubble {
                x: 78,
                y: 14,
                width: 19,
                height: 14,
            },
            Bubble {
                x: 69,
                y: 38,
                width: 19,
                height: 12,
            },
        ],
        "waiting-machine" => &[
            Bubble {
                x: 9,
                y: 15,
                width: 24,
                height: 13,
            },
            Bubble {
                x: 13,
                y: 35,
                width: 18,
                height: 12,
            },
            Bubble {
                x: 36,
                y: 8,
                width: 32,
                height: 47,
            },
        ],
        "trophy-boss" => &[Bubble {
            x: 6,
            y: 6,
            width: 38,
            height: 26,
        }],
        "scolding" => &[Bubble {
            x: 29,
            y: 10,
            width: 44,
            height: 17,
        }],
        "prisoners" => &[
            Bubble {
                x: 9,
                y: 10,
                width: 18,
                height: 18,
            },
            Bubble {
                x: 30,
                y: 10,
                width: 18,
                height: 18,
            },
            Bubble {
                x: 52,
                y: 10,
                width: 12,
                height: 18,
            },
            Bubble {
                x: 68,
                y: 8,
                width: 26,
                height: 22,
            },
        ],
        "wellness" => &[
            Bubble {
                x: 72,
                y: 22,
                width: 16,
                height: 12,
            },
            Bubble {
                x: 15,
                y: 35,
                width: 15,
                height: 12,
            },
            Bubble {
                x: 37,
                y: 30,
                width: 28,
                height: 15,
            },
        ],
        "gold-board" => &[Bubble {
            x: 28,
            y: 10,
            width: 48,
            height: 25,
        }],
        "root-cause" => &[
            Bubble {
                x: 33,
                y: 8,
                width: 36,
                height: 41,
            },
            Bubble {
                x: 73,
                y: 8,
                width: 19,
                height: 12,
            },
            Bubble {
                x: 74,
                y: 25,
                width: 14,
                height: 10,
            },
        ],
        "paper-boss" => &[Bubble {
            x: 38,
            y: 8,
            width: 46,
            height: 28,
        }],
        "finger-pointing" => &[
            Bubble {
                x: 7,
                y: 7,
                width: 40,
                height: 28,
            },
            Bubble {
                x: 53,
                y: 8,
                width: 41,
                height: 28,
            },
        ],
        "control-room" => &[Bubble {
            x: 24,
            y: 6,
            width: 52,
            height: 11,
        }],
        "medal" => &[Bubble {
            x: 26,
            y: 9,
            width: 46,
            height: 19,
        }],
        "stopped-line" => &[Bubble {
            x: 7,
            y: 6,
            width: 48,
            height: 27,
        }],
        _ => &[],
    }
}

/// One cartoon: the picture, the habit it is about and what is said in its bubbles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cartoon {
    /// The file of the picture, without `.png`.
    pub image: &'static str,
    /// The habit, in a word or two.
    pub theme: &'static str,
    /// One line for each bubble used.
    pub says: &'static [&'static str],
}

const fn cartoon(
    image: &'static str,
    theme: &'static str,
    says: &'static [&'static str],
) -> Cartoon {
    Cartoon { image, theme, says }
}

pub const CARTOONS: [Cartoon; 159] = [
    cartoon(
        "hero-1",
        "Hero culture",
        &[
            "Yes, I solved the problem!",
            "No. You made even more of a mess.",
        ],
    ),
    cartoon(
        "hero-2",
        "Hero culture",
        &["I fixed it. Again!", "You fixed the symptom. Again."],
    ),
    cartoon(
        "hero-3",
        "Hero culture",
        &["The same hero, the same fire, the third time this month."],
    ),
    cartoon(
        "hero-4",
        "Hero culture",
        &["Only I can save the day!", "That is the problem."],
    ),
    cartoon(
        "blame",
        "Blame",
        &["Human error.", "Why did the system allow it?"],
    ),
    cartoon(
        "shouting",
        "Blame",
        &["Shouting finds a culprit, not a cause."],
    ),
    cartoon(
        "culprit",
        "Blame",
        &["Who did it? Wrong question: what allowed it?"],
    ),
    cartoon(
        "meeting",
        "Fear to report",
        &["Why did nobody tell me?", "Because last time you shouted."],
    ),
    cartoon(
        "blame",
        "Quality department",
        &[
            "Quality's fault!",
            "Quality is a department, not a shield.",
        ],
    ),
    cartoon(
        "alarm",
        "Ignored signal",
        &["The alarm has been on since March."],
    ),
    cartoon(
        "fire-3",
        "Firefighting",
        &["Kaizen on Friday, firefighting from Monday.", "Help!"],
    ),
    cartoon(
        "fire-3",
        "Audit panic",
        &["The audit was announced three weeks ago, so the line has never been cleaner.", "Eek!"],
    ),
    cartoon(
        "profit",
        "Profit before quality",
        &["Scrap is just a number, until it is a claim."],
    ),
    cartoon(
        "money",
        "Profit before quality",
        &["Money on the table, quality in the corner."],
    ),
    cartoon(
        "profit",
        "Gaming the KPI",
        &["The KPI is green because we changed its definition."],
    ),
    cartoon(
        "silence-1",
        "Silence",
        &["Does anyone have an opinion? Anyone?"],
    ),
    cartoon(
        "silence-2",
        "Silence",
        &["A silent meeting is not an agreed one."],
    ),
    cartoon(
        "silence-2",
        "Distance",
        &["The decision was made upstairs. The line heard about it on Monday."],
    ),
    cartoon(
        "workload",
        "Avoiding digitalisation",
        &[
            "We have always done it on paper.",
            "I typed it into the system. Twice.",
        ],
    ),
    cartoon(
        "despair",
        "Avoiding digitalisation",
        &["The spreadsheet only one person understands. She is on holiday."],
    ),
    cartoon(
        "workload",
        "Avoiding digitalisation",
        &["Digital? Our process is too special.", "Every process is."],
    ),
    cartoon(
        "workload",
        "Workload",
        &["Same job...", "...different pile."],
    ),
    cartoon(
        "idle",
        "Line improvement",
        &["The operator knew it a year ago. Nobody asked."],
    ),
    cartoon(
        "idle",
        "Line improvement",
        &["Ideas for improvement: collected, filed, never read."],
    ),
    cartoon(
        "idle",
        "Line improvement",
        &["The fix is a sticker on the machine."],
    ),
    cartoon(
        "meeting",
        "Line improvement",
        &["Is the containment temporary?", "Since 2019."],
    ),
    cartoon(
        "alarm",
        "Documents",
        &["The work instruction is perfect. It is in a drawer."],
    ),
    cartoon(
        "silence-1",
        "Training",
        &["A signed training is not a learned one."],
    ),
    cartoon(
        "blame",
        "Root cause",
        &["Operator error.", "Action: retraining. Again."],
    ),
    cartoon("fire", "Audit", &["Audit passed!"]),
    cartoon("fire", "Audit", &["Zero findings!"]),
    cartoon("fire-2", "Certificate", &["ISO says yes."]),
    cartoon("fire-2", "Closed on paper", &["Action closed."]),
    cartoon(
        "fire-3",
        "Audit",
        &["Audit passed. The plant is still on fire.", "Run!"],
    ),
    cartoon(
        "fire-3",
        "Audit",
        &["The certificate is on the wall. The scrap is in the bin.", "Send help."],
    ),
    cartoon(
        "fire-3",
        "Audit",
        &["Zero findings, because the auditor saw only the good line.", "Mum?"],
    ),
    cartoon(
        "fire-3",
        "Audit",
        &["Everything is documented. Nothing is understood.", "Fire?"],
    ),
    cartoon(
        "fire-3",
        "Audit",
        &["Audit succeeded. The customer complaints succeeded too.", "It glows?"],
    ),
    cartoon(
        "silence-1",
        "Audit",
        &["The audit checks the folder, not the factory."],
    ),
    cartoon(
        "silence-2",
        "Audit",
        &["The auditor asked for the procedure. Nobody had followed it."],
    ),
    cartoon(
        "silence-1",
        "Audit",
        &["We are ready for the audit: the records are in order, the line is not."],
    ),
    cartoon("despair", "Audit", &["Signed, stamped, and still wrong."]),
    cartoon(
        "profit",
        "Management review",
        &["Management review: every light is green, the customer is red."],
    ),
    cartoon(
        "profit",
        "Compliance",
        &["Compliant is not the same as good."],
    ),
    cartoon(
        "silence-2",
        "Gemba",
        &["The gemba walk happened at nine, on the one clean line."],
    ),
    cartoon(
        "alarm",
        "Customer visit",
        &["Spotless on Tuesday. Normal on Wednesday."],
    ),
    cartoon(
        "silence-1",
        "Certificate",
        &["The certificate is for the sales brochure. The process is for nobody."],
    ),
    cartoon(
        "profit",
        "Cost cutting",
        &["We saved on inspection. The claim cost ten times more."],
    ),
    cartoon(
        "silence-2",
        "Corrective action",
        &["The corrective action is \"be more careful\". It was also last year's."],
    ),
    cartoon(
        "despair",
        "Lessons learned",
        &["Lessons learned: written, filed, repeated next year."],
    ),
    cartoon(
        "idle",
        "Improvement",
        &["The improvement only works when its inventor is on shift."],
    ),
    cartoon(
        "silence-1",
        "Standardisation",
        &["Standardised: every shift now does it differently, in the same way."],
    ),
    cartoon(
        "healthy-1",
        "Team culture",
        &["We report early and we fix it together."],
    ),
    cartoon(
        "healthy-2",
        "Team culture",
        &["A problem shown is a problem half solved."],
    ),
    cartoon("puppets", "Empowerment", &["Voice", "Trust", "Culture"]),
    cartoon(
        "puppets",
        "Empowerment",
        &["Autonomy", "Ownership", "Agility"],
    ),
    cartoon(
        "waiting-machine",
        "Maintenance",
        &[
            "How long have we been waiting?",
            "Since the audit.",
            "Preventive maintenance: planned for next year. Budget: none.",
        ],
    ),
    cartoon(
        "trophy-boss",
        "Hero culture",
        &["She puts out a fire every week. Why can't you be more like her?"],
    ),
    cartoon(
        "trophy-boss",
        "Hero culture",
        &["Employee of the month: the one who lit last month's fire."],
    ),
    cartoon(
        "scolding",
        "Blame",
        &["I don't want problems. I want solutions, and someone to blame."],
    ),
    cartoon(
        "scolding",
        "Blame",
        &["We have no blame culture here. Now tell me who did it!"],
    ),
    cartoon(
        "prisoners",
        "Empty slogans",
        &[
            "Our people are our greatest asset",
            "Zero defects",
            "Quality first",
            "Satisfaction survey today. Everyone is satisfied.",
        ],
    ),
    cartoon(
        "prisoners",
        "Fear to report",
        &[
            "Speak up!",
            "No-blame culture",
            "Open door",
            "I have a mortgage.",
        ],
    ),
    cartoon(
        "wellness",
        "Workload",
        &[
            "I'm fine. All fine.",
            "Resting.",
            "Wellness week: attendance mandatory",
        ],
    ),
    cartoon(
        "gold-board",
        "Profit before quality",
        &["Record profit. Quality budget: minus 40 percent."],
    ),
    cartoon(
        "gold-board",
        "Profit before quality",
        &["Q3: record profit. Customer complaints: also a record."],
    ),
    cartoon(
        "root-cause",
        "Root cause",
        &[
            "Root cause: human error. Action: retraining.",
            "Again?",
            "Why?",
        ],
    ),
    cartoon(
        "paper-boss",
        "Root cause",
        &["Who is responsible for this? I want a name, not a root cause!"],
    ),
    cartoon(
        "paper-boss",
        "Corrective action",
        &["Why is that complaint still open?! It has only been four months."],
    ),
    cartoon(
        "finger-pointing",
        "Blame",
        &[
            "It was the supplier's fault.",
            "It was the operator's fault.",
        ],
    ),
    cartoon(
        "finger-pointing",
        "Blame",
        &["Production caused it.", "Quality should have caught it."],
    ),
    cartoon(
        "finger-pointing",
        "Blame",
        &[
            "That is not my department.",
            "Nobody's. That is why it is still open.",
        ],
    ),
    cartoon(
        "control-room",
        "Ignored signal",
        &["4,312 alarms acknowledged. Zero read."],
    ),
    cartoon(
        "control-room",
        "Gaming the KPI",
        &["All KPIs green. Please do not look out of the window."],
    ),
    cartoon(
        "medal",
        "Hero culture",
        &["A medal for the firefighter! Who lit the fire? Not important."],
    ),
    cartoon(
        "stopped-line",
        "Line improvement",
        &["Third stop this week. Cause: unknown. Action: a workshop."],
    ),
    // --- Artificial intelligence ---
    cartoon(
        "despair",
        "AI",
        &["The AI predicted the failure three weeks ago. Nobody read the prediction."],
    ),
    cartoon(
        "alarm",
        "AI",
        &["An AI watches the machine. It waits with us."],
    ),
    cartoon(
        "control-room",
        "AI",
        &["The AI says everything is fine. It was trained on our reports."],
    ),
    cartoon(
        "gold-board",
        "AI",
        &["AI business case: save 30 percent by removing the people who know how it works."],
    ),
    cartoon(
        "finger-pointing",
        "AI",
        &[
            "The AI decided it.",
            "The AI has no mortgage. You do.",
        ],
    ),
    cartoon(
        "meeting",
        "AI",
        &["Let's put it into the AI!", "The data is on paper."],
    ),
    cartoon(
        "waiting-machine",
        "AI",
        &[
            "Predictive maintenance!",
            "It knew.",
            "AI says: the machine will fail, confidence 99 percent. Spare part: not available.",
        ],
    ),
    cartoon(
        "shouting",
        "AI",
        &["The chatbot apologises. Politely. Again."],
    ),
    cartoon(
        "silence-1",
        "AI",
        &["Nobody speaks up in this company. The AI learned from us and does the same."],
    ),
    cartoon(
        "root-cause",
        "AI",
        &[
            "Root cause: the model. Action: retrain the model.",
            "Again?",
            "And the people?",
        ],
    ),
    cartoon(
        "prisoners",
        "AI",
        &[
            "AI first",
            "Data driven",
            "Human in the loop",
            "I am the human in the loop. I only click OK.",
        ],
    ),
    cartoon(
        "hero-2",
        "AI",
        &[
            "I asked the AI for the root cause.",
            "It found the person who typed the data.",
        ],
    ),
    // --- Project management ---
    cartoon(
        "stopped-line",
        "Project management",
        &["Project status: green. Reality: red. The board receives the green one."],
    ),
    cartoon(
        "idle",
        "Project management",
        &["Milestone reached. Nothing works yet. On to the next milestone."],
    ),
    cartoon(
        "gold-board",
        "Project management",
        &["Scope: everything. Budget: half. Deadline: Friday. Quality: optional."],
    ),
    cartoon(
        "waiting-machine",
        "Project management",
        &[
            "When do we go live?",
            "After go-live.",
            "Go-live: postponed. Cause: unknown. Status: green.",
        ],
    ),
    cartoon(
        "meeting",
        "Project management",
        &["Is the project on track?", "Which track?"],
    ),
    cartoon(
        "workload",
        "Project management",
        &[
            "Two weeks late.",
            "Add more people. Then we will be four weeks late.",
        ],
    ),
    cartoon(
        "trophy-boss",
        "Project management",
        &["Project closed on time. The customer does not use it, but it was on time."],
    ),
    cartoon(
        "scolding",
        "Project management",
        &["I want a project plan without risks. Risks are negative thinking."],
    ),
    cartoon(
        "medal",
        "Project management",
        &["A medal for the project manager: delivered on time. The product is another matter."],
    ),
    cartoon(
        "despair",
        "Project management",
        &["Lessons learned workshop number seven. Same lessons. Same project."],
    ),
    cartoon(
        "root-cause",
        "Project management",
        &[
            "Root cause: unrealistic schedule. Action: a new unrealistic schedule.",
            "Again?",
            "Yes.",
        ],
    ),
    cartoon(
        "paper-boss",
        "Project management",
        &["Zero risks in the register? Excellent. Keep it that way."],
    ),
    // --- Operations manager ---
    cartoon(
        "idle",
        "Operations",
        &["The line is down, but OEE is 85 percent. We do not count stops under an hour."],
    ),
    cartoon(
        "stopped-line",
        "Operations",
        &["Output first. Quality can catch up on the weekend."],
    ),
    cartoon(
        "control-room",
        "Operations",
        &["OEE 92 percent. The customer has been waiting since May."],
    ),
    cartoon(
        "alarm",
        "Operations",
        &["Do not stop the line. We fix it after the shipment."],
    ),
    cartoon(
        "scolding",
        "Operations",
        &["I do not care why it stopped. I care how many pieces are on the pallet."],
    ),
    cartoon(
        "trophy-boss",
        "Operations",
        &["Record output this month! Scrap? Hide it in rework."],
    ),
    cartoon(
        "money",
        "Operations",
        &["Shipped on time. Rest: next month."],
    ),
    cartoon(
        "shouting",
        "Operations",
        &["Ship it now. Rework it at the customer."],
    ),
    cartoon(
        "waiting-machine",
        "Operations",
        &[
            "Maintenance window?",
            "No window, no repair.",
            "Preventive maintenance: cancelled, output target. Breakdown maintenance: unlimited.",
        ],
    ),
    cartoon(
        "finger-pointing",
        "Operations",
        &[
            "The line stopped because of maintenance.",
            "Maintenance says: because of how you run the line.",
        ],
    ),
    cartoon(
        "gold-board",
        "Operations",
        &["Shift report: output 100 percent. Scrap: see the other report. The other report: missing."],
    ),
    cartoon(
        "medal",
        "Operations",
        &["Manager of the quarter: highest output, highest scrap. We only reward output."],
    ),
    cartoon(
        "hero-3",
        "Operations",
        &["The operations manager saves the shipment every Friday. He caused it every Monday."],
    ),
    // --- Passing the buck, toxic relationships ---
    cartoon(
        "finger-pointing",
        "Passing the buck",
        &[
            "I am not responsible, I only approved it.",
            "I am not responsible, I only did it.",
        ],
    ),
    cartoon(
        "finger-pointing",
        "Passing the buck",
        &["Whose problem is this?", "Whoever still works here."],
    ),
    cartoon(
        "finger-pointing",
        "Toxic relationships",
        &[
            "It was an unclear requirement.",
            "It was an unclear person.",
        ],
    ),
    cartoon(
        "blame",
        "Passing the buck",
        &["Not me!", "It was the new guy. He left last year. Perfect."],
    ),
    cartoon(
        "blame",
        "Passing the buck",
        &["It is not my fault.", "It never is. It never was. It never will be."],
    ),
    cartoon(
        "scolding",
        "Passing the buck",
        &["I take full responsibility. Now tell me whose fault it is."],
    ),
    cartoon(
        "paper-boss",
        "Toxic relationships",
        &["In this company we do not look for the guilty. We look until we find one."],
    ),
    cartoon(
        "culprit",
        "Passing the buck",
        &["Root cause found: the new employee. Corrective action: dismissal."],
    ),
    cartoon(
        "trophy-boss",
        "Passing the buck",
        &["Success has many fathers. Failure has you."],
    ),
    cartoon(
        "medal",
        "Passing the buck",
        &["I take the credit for the result and none for the cause."],
    ),
    cartoon(
        "prisoners",
        "Passing the buck",
        &[
            "Own it",
            "Take the lead",
            "Not my job",
            "Who is responsible? Nobody, we are a team.",
        ],
    ),
    cartoon(
        "meeting",
        "Toxic relationships",
        &[
            "Who agreed to this deadline?",
            "You did. In an email you did not read.",
        ],
    ),
    cartoon(
        "hero-4",
        "Passing the buck",
        &["Success is my merit.", "Failure is the team's."],
    ),
    cartoon(
        "hero-1",
        "Passing the buck",
        &[
            "It worked because of my leadership.",
            "It failed because of your execution.",
        ],
    ),
    cartoon(
        "shouting",
        "Passing the buck",
        &["Responsible? Everybody. So nobody."],
    ),
    cartoon(
        "silence-2",
        "Passing the buck",
        &["Who is responsible for this? Total silence. Everybody studies their screens."],
    ),
    cartoon(
        "silence-1",
        "Toxic relationships",
        &["Silence is not agreement. It is fear of being the next one to be blamed."],
    ),
    cartoon(
        "wellness",
        "Toxic relationships",
        &[
            "We are a family.",
            "Always on.",
            "Overtime shows passion",
        ],
    ),
    cartoon(
        "root-cause",
        "Passing the buck",
        &[
            "Root cause: someone else. Action: an email with everybody in copy.",
            "Again?",
            "Reply all.",
        ],
    ),
    cartoon(
        "puppets",
        "Toxic relationships",
        &["Delegate", "Trust", "Blame"],
    ),
    cartoon(
        "fire-3",
        "Passing the buck",
        &["We both agree: it was the other department."],
    ),
    cartoon("fire", "Passing the buck", &["Not my fire."]),
    cartoon("fire-2", "Passing the buck", &["Not my fire either."]),
    cartoon(
        "despair",
        "Toxic relationships",
        &["Nobody told me. Nobody ever tells me. That is why I am the boss."],
    ),
    cartoon(
        "idle",
        "Passing the buck",
        &["Everybody is waiting for somebody else to take ownership."],
    ),
    cartoon(
        "money",
        "Passing the buck",
        &["Blame? Never. Credit? Always."],
    ),
    cartoon(
        "profit",
        "Passing the buck",
        &["Profit is the result of my decisions. Losses are the market's."],
    ),
    cartoon(
        "workload",
        "Toxic relationships",
        &["Too much!", "Prioritise. Then own what you drop."],
    ),
    // --- Background voices and absurd black humor ---
    cartoon(
        "silence-2",
        "Overtime",
        &[
            "Overtime is voluntary. Everybody volunteers.",
            "Help!",
            "Zzz...",
            "One more hour.",
            "Since Monday.",
        ],
    ),
    cartoon(
        "silence-2",
        "Overtime",
        &[
            "Work-life balance: we have a poster about it.",
            "Hello?",
            "Alive?",
            "Shh.",
            "Day four.",
        ],
    ),
    cartoon(
        "profit",
        "Profit before quality",
        &[
            "Record profit! Quality? Later.",
            "Help!",
            "I sank.",
            "More gold!",
        ],
    ),
    cartoon(
        "silence-1",
        "Silence",
        &["Nobody speaks up.", "Is the ceiling falling?"],
    ),
    cartoon(
        "healthy-2",
        "Team culture",
        &[
            "A problem shown is a problem half solved.",
            "A problem hidden earns a bonus.",
        ],
    ),
    cartoon(
        "idle",
        "Operations",
        &[
            "The line has been down since Monday.",
            "Maintenance is on the way. From Poland. On foot.",
        ],
    ),
    cartoon(
        "despair",
        "AI",
        &["I asked the AI for a miracle. It sent a spreadsheet."],
    ),
    cartoon(
        "stopped-line",
        "Line improvement",
        &["The line has been stopped since the moon landing."],
    ),
    cartoon(
        "shouting",
        "Toxic relationships",
        &["Stop shouting! That is the fire alarm."],
    ),
    cartoon(
        "gold-board",
        "Project management",
        &["Project plan: hope. Risk plan: more hope. Contingency: prayer."],
    ),
    cartoon(
        "puppets",
        "Project management",
        &["Agile", "Scrum", "Waterfall"],
    ),
    cartoon(
        "prisoners",
        "Project management",
        &[
            "Sprint",
            "Stand-up",
            "Retro",
            "We have been in this sprint since 2019.",
        ],
    ),
    cartoon(
        "control-room",
        "Operations",
        &["Do not press the red button. It works."],
    ),
    cartoon(
        "wellness",
        "Toxic relationships",
        &["Stay positive.", "Positive.", "Resilience training: Friday"],
    ),
    cartoon(
        "silence-2",
        "Overtime",
        &[
            "Employee of the month: has not left since Friday.",
            "Help!",
            "Alive?",
            "He is fine.",
            "Efficient!",
        ],
    ),
    cartoon(
        "wellness",
        "Overtime",
        &[
            "Love overtime.",
            "Resting.",
            "Voluntary overtime: mandatory",
        ],
    ),
    cartoon(
        "wellness",
        "Overtime",
        &[
            "14 hours today.",
            "Passing out.",
            "Dedication is our core value",
        ],
    ),
    cartoon(
        "workload",
        "Overtime",
        &[
            "Weekend again?",
            "Overtime is not a problem. It is a lifestyle.",
        ],
    ),
];

/// The cartoon for a number; any number gives one.
pub fn cartoon_for(seed: usize) -> &'static Cartoon {
    &CARTOONS[seed % CARTOONS.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_number_gives_a_cartoon() {
        assert_eq!(cartoon_for(0), &CARTOONS[0]);
        assert_eq!(cartoon_for(CARTOONS.len()), &CARTOONS[0]);
        assert!(!cartoon_for(usize::MAX).image.is_empty());
    }

    #[test]
    fn every_line_has_a_bubble_to_be_written_in() {
        for cartoon in CARTOONS {
            assert!(!cartoon.image.is_empty() && !cartoon.image.contains('.'));
            assert!(!cartoon.theme.is_empty() && !cartoon.says.is_empty());
            let room = bubbles(cartoon.image);
            assert!(
                cartoon.says.len() <= room.len(),
                "{}: {} lines, {} bubbles",
                cartoon.image,
                cartoon.says.len(),
                room.len()
            );
            for line in cartoon.says {
                assert!(line.len() > 3, "{line}");
            }
            for place in room {
                assert!(
                    place.width > 0
                        && place.height > 0
                        && u16::from(place.x) + u16::from(place.width) <= 100
                        && u16::from(place.y) + u16::from(place.height) <= 100,
                    "{}",
                    cartoon.image
                );
            }
        }
    }

    #[test]
    fn the_cultures_the_owner_named_are_there() {
        for theme in [
            "Hero culture",
            "Avoiding digitalisation",
            "Line improvement",
            "Audit",
            "Team culture",
            "Blame",
            "AI",
            "Project management",
            "Operations",
            "Passing the buck",
            "Toxic relationships",
        ] {
            assert!(CARTOONS.iter().any(|c| c.theme == theme), "{theme}");
        }
    }
}
