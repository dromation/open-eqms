//! Work instructions across the business functions (PRS-000 Section 50): each a list of
//! steps with the evidence that shows a step was taken and the condition under which it is
//! done. The steps follow publicly known practice; no company, program or product is named
//! (Section 50.8). This is demo content of the kind a Content Package would supply.

/// One step: what is done, what shows it, and when it is finished.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub title: &'static str,
    pub evidence: &'static str,
    pub done_when: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Guide {
    pub id: &'static str,
    pub title: &'static str,
    pub steps: &'static [Step],
}

const fn step(title: &'static str, evidence: &'static str, done_when: &'static str) -> Step {
    Step {
        title,
        evidence,
        done_when,
    }
}

pub const GUIDE_IDS: [&str; 8] = [
    "engineering_automotive",
    "engineering_medical",
    "process_station",
    "business_stage_gate",
    "business_agile",
    "sales",
    "development",
    "marketing",
];

pub const GUIDES: [Guide; 8] = [
    Guide {
        id: "engineering_automotive",
        title: "Engineering: automotive part development (APQP)",
        steps: &[
            step(
                "Offer and feasibility",
                "Requirements received, feasibility review, rules of each target market",
                "Every requirement is answered: can be met, cannot, or open with an owner",
            ),
            step(
                "Concept and simulation",
                "Concept, simulation results, cost estimate, risk assessment",
                "A concept is chosen and its risks have owners",
            ),
            step(
                "Geometry, BOM, DFMEA and control plan",
                "Reference points, BOM, DFMEA, pre-series control plan, appearance limits, material declaration",
                "Each characteristic has a limit and a control; appearance has a pass or fail rule",
            ),
            step(
                "Design verification and design freeze",
                "Test plan, test reports, revised DFMEA and control plan, design release",
                "Every test passes the limits and the appearance rules together; nothing carried over unchecked",
            ),
            step(
                "Procurement and tooling",
                "Tooling and test rig orders, supplier assessment",
                "Tools and rigs are accepted and suppliers are assessed",
            ),
            step(
                "Production validation, PPAP and run at rate",
                "Tests on parts from the line, measurement studies, capacity run, submission warrant",
                "The customer has accepted the submission",
            ),
            step(
                "Series handover",
                "Handover record to the production team",
                "Production has accepted the product and its control plan",
            ),
        ],
    },
    Guide {
        id: "engineering_medical",
        title: "Engineering: medical device design (ISO 13485 7.3)",
        steps: &[
            step(
                "Design and development planning",
                "Plan with stages, responsibilities and reviews",
                "The plan is approved",
            ),
            step(
                "Design inputs",
                "Requirements: function, performance, usability, regulation, risk",
                "Inputs are reviewed, complete and not in conflict",
            ),
            step(
                "Design outputs",
                "Specifications, drawings, device master record",
                "Each input is met by an output",
            ),
            step(
                "Design review",
                "Review record with attendees and actions",
                "Actions of the review are closed or planned",
            ),
            step(
                "Design verification",
                "Test, inspection or analysis reports; risk controls verified",
                "Outputs meet inputs; a failure goes back to outputs or inputs and is verified again",
            ),
            step(
                "Design validation",
                "Validation report on production-equivalent units in use conditions",
                "User needs and intended use are met",
            ),
            step(
                "Design transfer",
                "Transfer record into production",
                "Production can make the device to the master record",
            ),
            step(
                "Control of design changes",
                "Change records with review and re-verification",
                "Each change is assessed, verified and approved before it is made",
            ),
        ],
    },
    Guide {
        id: "process_station",
        title: "Process: work at a station",
        steps: &[
            step(
                "Characteristic and control plan entry",
                "The control plan line the station works to",
                "The operator knows the limit, the method, the sample and the frequency",
            ),
            step(
                "Mistake-proofing check",
                "Record of the check with a known bad part",
                "The device stops or signals the bad part",
            ),
            step(
                "Material flow (first in or first expired, first out)",
                "Lot and date on what is staged",
                "The oldest or first to expire is used first",
            ),
            step(
                "Reaction plan",
                "Written reaction for a part out of limits",
                "The operator can say what to do, with what and whom to call",
            ),
            step(
                "Operator trained",
                "Training record on the current revision",
                "The operator has shown the work to a trainer",
            ),
        ],
    },
    Guide {
        id: "business_stage_gate",
        title: "Business: program with stage gates",
        steps: &[
            step(
                "Idea and scope",
                "Short description, scope and owner",
                "The gate decides to study it",
            ),
            step(
                "Business case",
                "Cost by labor, material, tooling and overhead; break-even; risks",
                "The gate decides to develop it",
            ),
            step(
                "Development",
                "Schedule with milestones, progress and spend",
                "The deliverables of the plan exist",
            ),
            step(
                "Validation",
                "Test and trial results",
                "The gate decides to launch",
            ),
            step(
                "Launch and review",
                "Launch record and lessons",
                "Results are compared with the business case",
            ),
        ],
    },
    Guide {
        id: "business_agile",
        title: "Business: program worked in sprints",
        steps: &[
            step(
                "Backlog",
                "Ordered list of items with what counts as done",
                "The top items are small enough to start",
            ),
            step(
                "Sprint planning",
                "Sprint goal and the items taken",
                "The team has agreed the goal",
            ),
            step(
                "Sprint",
                "Items finished and what blocked them",
                "The sprint has ended",
            ),
            step(
                "Review",
                "What was shown and what was said",
                "The backlog is reordered",
            ),
            step(
                "Retrospective",
                "One or a few changes to how the team works",
                "Each change has an owner",
            ),
        ],
    },
    Guide {
        id: "sales",
        title: "Sales and market connection",
        steps: &[
            step(
                "Market assessment (PESTEL)",
                "Political, economic, social, technological, environmental and legal factors",
                "Each factor that matters has its source",
            ),
            step(
                "Prospects",
                "List of prospects and why each fits",
                "Each prospect has a next action and an owner",
            ),
            step(
                "Contact and qualification",
                "Record of the contact and the need",
                "The need, the decision and the timing are known or listed as unknown",
            ),
            step("Offer", "Quotation sent", "The offer has a validity date"),
            step(
                "Contract review",
                "Requirements compared with what can be delivered",
                "Differences are agreed in writing before the order is accepted",
            ),
        ],
    },
    Guide {
        id: "development",
        title: "Development and research",
        steps: &[
            step(
                "Mode of the work",
                "Said whether it is new, reverse or re-engineering, and what it starts from",
                "The starting point is named",
            ),
            step(
                "Requirements",
                "Needs turned into requirements with measures",
                "Each requirement can be tested",
            ),
            step(
                "Concept selection",
                "Concepts compared on weighted criteria",
                "A concept is chosen with its weak points named",
            ),
            step(
                "Design for manufacture and assembly",
                "Findings of manufacturing and assembly",
                "Findings are taken into the design or refused with a reason",
            ),
            step(
                "Failure analysis (FMEA and fault tree)",
                "FMEA from the parts up, fault tree from the top event down",
                "High risks have verified controls",
            ),
            step(
                "Verification",
                "Test reports against the requirements",
                "Every requirement passes, after as many loops as it takes",
            ),
        ],
    },
    Guide {
        id: "marketing",
        title: "Marketing plan",
        steps: &[
            step(
                "Environment (PESTEL)",
                "Factors with their sources",
                "What changes the plan is named",
            ),
            step(
                "Product",
                "What is offered and to whom",
                "The customer group and need are named",
            ),
            step("Price", "Price and its basis", "The price covers the cost case"),
            step("Place", "Channels and their cost", "Each channel has an owner"),
            step(
                "Promotion",
                "Actions, budget and how results are measured",
                "Each action has a measure",
            ),
            step(
                "Plan review",
                "Review record with decisions",
                "The plan is approved or returned with reasons",
            ),
        ],
    },
];

pub fn guide(id: &str) -> Option<&'static Guide> {
    GUIDES.iter().find(|guide| guide.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_guide_has_its_name_and_complete_steps() {
        assert_eq!(GUIDES.map(|guide| guide.id), GUIDE_IDS);
        for guide in GUIDES {
            assert!((5..=12).contains(&guide.steps.len()), "{}", guide.id);
            for step in guide.steps {
                assert!(!step.title.is_empty() && !step.evidence.is_empty());
                assert!(!step.done_when.is_empty(), "{}: {}", guide.id, step.title);
            }
        }
        assert!(guide("none").is_none());
    }
}
