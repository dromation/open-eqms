//! A development aid, test builds only: the window draws itself into an image in memory and
//! writes it as a PPM file, so its layout can be checked without looking at anyone's screen.
//! No window is shown. Run it on its own:
//!
//! `OPEN_EQMS_SNAPSHOT_DIR=<dir> cargo test -p open-eqms-desktop snapshot -- --ignored`

use crate::{build_ui, friendliness, refresh, Msg, ViewState};
use fltk::{
    app,
    enums::{Color, FrameType},
    prelude::*,
    surface::ImageSurface,
};
use open_eqms_demo::cli;
use open_eqms_demo::scenario::DemoApp;
use std::io::Write;

pub const DATA: &str = r#"define-level System 1
define-level Process 2
define-level Step 3
add-subject "Cooling line" System
add-subject "Cooling process" Process --parent=q-0004
add-subject "Quench step" Step --parent=q-0005
define-characteristic "Cycle time" --kind=process --value-space=quantitative --unit=s --domain=functional
define-characteristic "Water temperature" --kind=process --value-space=quantitative --unit=C --domain=thermal --significance=special
define-characteristic "Part hardness" --kind=product --value-space=quantitative --unit=HRC --significance=critical
define-characteristic "Operator competence" --kind=human --value-space=ordinal
assign-characteristic q-0007 q-0005 --requirement="<= 30 s"
assign-characteristic q-0008 q-0006 --role=controlled --requirement="20-30 C"
assign-characteristic q-0009 q-0004 --requirement=">= 55 HRC"
assign-characteristic q-0010 q-0006 --role=observed
add-control q-0012 --method=spc_chart --technique=thermocouple --sample=1 --frequency=continuous --reaction="stop quench"
add-failure-mode q-0012 "Temperature too high" --effect="Soft parts" --effect-level=end --severity=7
add-failure-cause q-0016 "Cooling pump failure" --type=process --occurrence=6 --detection=8 --prevention="Pump maintenance plan"
register-asset --identity-label="Thermocouple TC-3" --serial-number=TC3
set-control-gauge q-0015 asset-0001
open-8d q-0016 "Soft parts at customer" --owner=QE --team=T
add-action q-0017 "Add flow sensor" --type=process --responsible=M --due=2026-12-15
set-action-status q-0019 completed"#;

/// An application with a little of everything in it, for looking at and for the tests; with
/// it an order, a claim and a machine of it.
pub fn sample_app() -> (DemoApp, String, String, String) {
    let mut demo = DemoApp::new();
    for line in DATA.lines() {
        let output = cli::run_command(&mut demo, &cli::split_command_line(line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    // A design risk linked to another characteristic, and a part with its paperwork.
    for line in [
        r#"easy-risk q-0013 "Too soft" "Wrong steel grade" --effect="Wears early" --severity=7 --occurrence=2 --detection=5 --type=design --from=q-0012"#,
        "issue-instruction q-0006",
    ] {
        let output = cli::run_command(&mut demo, &cli::split_command_line(line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    let issued = demo.page("instructions", Some("q-0006")).unwrap().actions[0]
        .command
        .replace("<person>", "Ana")
        .replace("YYYY-MM-DD", "2026-12-07");
    for line in [
        issued.as_str(),
        r#"set-prevention q-0017 "Flow monitoring""#,
    ] {
        let output = cli::run_command(&mut demo, &cli::split_command_line(line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    // Values recorded one after another, the last one far away, for the control charts.
    for value in [
        "24", "25", "23", "26", "24", "25", "27", "24", "25", "26", "24", "23", "26", "25", "24",
        "33",
    ] {
        let line = format!("record-value q-0012 {value} --basis=measured --reference=TC-3");
        let output = cli::run_command(&mut demo, &cli::split_command_line(&line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    // A Gage R&R study: 3 appraisers, 5 parts, 2 trials; the third reads high on one part.
    let values = [
        "10.1 10.2 20.0 20.3 30.1 29.8 39.9 40.2 50.0 50.3",
        "10.3 10.0 20.2 20.1 30.0 30.4 40.1 39.8 50.2 50.1",
        "10.2 10.6 20.4 20.9 30.3 30.2 40.0 40.1 49.8 51.4",
    ]
    .join(" ");
    let line = format!(
        r#"add-msa-study "Thermocouple TC-3" --appraisers=3 --parts=5 --trials=2 --date=2026-12-01 --tolerance=60 --control=q-0015 --values="{values}""#
    );
    let output = cli::run_command(&mut demo, &cli::split_command_line(&line).unwrap());
    assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    // Two machines with orders and maintenance, one of them stopped for service.
    for line in [
        r#"register-asset --identity-label="CNC mill M-1" --asset-class=machine --serial-number=M1"#,
        r#"register-asset --identity-label="Lathe L-1" --asset-class=machine --serial-number=L1"#,
        r#"add-production-order "Housing run" --product=Housing --quantity=500 --due=2026-12-20 --machine=asset-0002 --customer=Customer"#,
        r#"add-production-order "Shaft run" --product=Shaft --quantity=300 --due=2026-12-14 --machine=asset-0003"#,
        r#"add-production-order "Cover run" --product=Cover --quantity=200 --due=2026-12-28"#,
        r#"add-maintenance "Spindle service" --machine=asset-0002 --kind=corrective --planned=2026-12-09"#,
        r#"add-maintenance "Lubrication" --machine=asset-0003 --kind=preventive --planned=2026-12-18"#,
    ] {
        let output = cli::run_command(&mut demo, &cli::split_command_line(line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    // The orders and the maintenance are found by their titles, whatever their ids are.
    let id_of = |demo: &mut DemoApp, page: &str, title: &str| {
        demo.page(page, None).unwrap().tables[0]
            .rows
            .iter()
            .find(|row| {
                row.cells.iter().any(
                    |cell| matches!(cell, open_eqms_demo::view_model::Cell::Text(t) if t == title),
                )
            })
            .map(|row| row.id.clone())
            .unwrap()
    };
    let housing = id_of(&mut demo, "production", "Housing run");
    let shaft = id_of(&mut demo, "production", "Shaft run");
    let service = id_of(&mut demo, "maintenance", "Spindle service");
    for line in [
        format!("report-production {housing} 310"),
        format!("report-production {shaft} 120"),
        format!("set-maintenance-status {service} in_progress"),
    ] {
        let output = cli::run_command(&mut demo, &cli::split_command_line(&line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    // Scrap on an order, a stop of a machine, and what became of the scrapped material.
    let machine = demo.page("operations", None).unwrap().tables[0]
        .rows
        .iter()
        .find(|row| {
            matches!(&row.cells[2], open_eqms_demo::view_model::Cell::Text(class) if class == "machine")
        })
        .map(|row| row.id.clone())
        .unwrap();
    for line in [
        format!("report-scrap {housing} 6 --reason=process"),
        format!("report-scrap {housing} 4 --reason=material"),
        format!("report-downtime {machine} 45 --reason=breakdown"),
    ] {
        let output = cli::run_command(&mut demo, &cli::split_command_line(&line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    let scrap = demo.page("waste", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    for line in [
        format!("record-waste {scrap} 12.5 --disposition=disposal --stream=\"steel chips\""),
        format!("record-waste {scrap} 2.5 --disposition=recycle --stream=\"steel chips\" --contractor=Acme"),
    ] {
        let output = cli::run_command(&mut demo, &cli::split_command_line(&line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    // The failure catalog: patterns in two areas, one of them named like an FMEA failure.
    for line in [
        r#"add-catalog-failure production "Tool breaks" --effect="Line stops" --cause="Wear" --severity=6"#,
        r#"add-catalog-failure ehs "Coolant leak" --effect="Spill on the floor" --severity=9"#,
    ] {
        let output = cli::run_command(&mut demo, &cli::split_command_line(line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    // The validation trajectory: tests part way through the stages of the product.
    let mut test = String::new();
    for line in [
        r#"add-validation-test "Thermal cycling" --kind=environmental --linked=q-0016 --due=2027-02-01"#,
        r#"add-validation-test "Vibration durability" --kind=durability"#,
        "set-validation-stage @ concept completed",
        "set-validation-stage @ design completed",
        "set-validation-stage @ prototype in_execution",
        "set-validation-stage @ verification overdue",
    ] {
        let line = line.replace('@', &test);
        let output = cli::run_command(&mut demo, &cli::split_command_line(&line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
        if test.is_empty() {
            test = demo.page("validation", None).unwrap().tables[0].rows[0]
                .id
                .clone();
        }
    }
    // The project as it is brought in: a scope and two requirements, one of them answered.
    for line in [
        r#"add-project-document scope "Cooling line" --body="Cool hardened hubs from 850 C in water. Out of scope: packaging.""#,
        r#"add-requirement "Part hardness >= 55 HRC" --priority=must --source="Customer drawing""#,
        r#"add-requirement "Cycle time <= 30 s" --priority=should --source="Customer drawing""#,
    ] {
        let output = cli::run_command(&mut demo, &cli::split_command_line(line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    // A claim part way through its steps, with a cause and a team member.
    let output = cli::run_command(
        &mut demo,
        &cli::split_command_line(
            r#"add-claim Rattle --customer=Customer --received=2026-12-01 --product=Housing --quantity=40 --value=8000 --description="Rattles when shaken""#,
        )
        .unwrap(),
    );
    assert_eq!(output.exit_code, 0, "{}", output.stderr);
    let claim = id_of(&mut demo, "claims", "Rattle");
    for line in [
        format!("set-claim-step {claim} 1-1 done --responsible=Ana --evidence=photo"),
        format!("set-claim-step {claim} 1-2 skipped --note=none"),
        format!("set-claim-step {claim} 1-3 done --responsible=Ana"),
        format!("set-claim-step {claim} 2-1 done --responsible=Ben"),
        format!("set-claim-step {claim} 2-2 in_progress --responsible=Ben --due=2026-12-12"),
        format!("add-claim-member {claim} Ana --role=Lead --department=Quality"),
        format!(
            r#"add-claim-cause {claim} Rattle --cause="Loose rivet" --category=method --severity=7 --focus=yes --action="Torque check""#
        ),
    ] {
        let output = cli::run_command(&mut demo, &cli::split_command_line(&line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    // What happened on the line before the claim: two thread changes scrap far more than the rest.
    for line in [
        "add-activity Start-up --kind=start_up --date=2026-11-05 --produced=300 --scrap=6 --machine=asset-0002",
        "add-activity Running --kind=running --date=2026-11-06 --produced=300 --scrap=3 --machine=asset-0002",
        r#"add-activity "Thread change" --kind=tool_change --date=2026-11-06 --produced=100 --scrap=40 --machine=asset-0002"#,
        "add-activity Running --kind=running --date=2026-11-07 --produced=300 --scrap=3 --machine=asset-0002",
        r#"add-activity "Thread change" --kind=tool_change --date=2026-11-07 --produced=100 --scrap=30 --machine=asset-0002"#,
        "add-activity Cleaning --kind=cleaning --date=2026-11-08 --produced=250 --scrap=5 --machine=asset-0002",
        "add-activity Running --kind=running --date=2026-11-08 --produced=300 --scrap=3 --machine=asset-0002",
        r#"add-activity "Thread change" --kind=tool_change --date=2026-11-09 --produced=100 --scrap=45 --machine=asset-0002"#,
        "add-activity Running --kind=running --date=2026-11-09 --produced=300 --scrap=4 --machine=asset-0002",
    ] {
        let output = cli::run_command(&mut demo, &cli::split_command_line(line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    let line = format!("trace-claim {claim} --from=2026-11-06 --to=2026-11-09");
    let output = cli::run_command(&mut demo, &cli::split_command_line(&line).unwrap());
    assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    (demo, housing, claim, machine)
}

/// What does not fit in the window: a shown widget that reaches out of the group that holds
/// it or lies over a neighbour, and a label wider than its widget. `skip` is a group whose
/// content is meant to be larger than itself (the scrolled page).
pub fn layout_faults(group: &fltk::group::Group, skip: fltk::app::WidgetPtr) -> Vec<String> {
    fn name(widget: &fltk::widget::Widget) -> String {
        let label = widget.label();
        let text = if label.is_empty() { "-" } else { &label };
        format!(
            "'{}' at {},{} {}x{}",
            text.chars().take(30).collect::<String>(),
            widget.x(),
            widget.y(),
            widget.w(),
            widget.h()
        )
    }
    fn walk(
        group: &fltk::group::Group,
        path: &str,
        skip: fltk::app::WidgetPtr,
        faults: &mut Vec<String>,
    ) {
        let children = (0..group.children())
            .filter_map(|index| group.child(index))
            .filter(|child| child.visible())
            .collect::<Vec<_>>();
        for (index, child) in children.iter().enumerate() {
            let here = format!("{path}/{index}");
            // A window's own children are placed from its corner, not from the screen's.
            let inside = child.x() >= group.x()
                && child.y() >= group.y()
                && child.x() + child.w() <= group.x() + group.w()
                && child.y() + child.h() <= group.y() + group.h();
            // (A scrollbar that is not needed is left at one pixel in the corner.)
            if child.w() > 1 && child.h() > 1 && !inside {
                faults.push(format!("{here} {} reaches out of its group", name(child)));
            }
            for other in &children[index + 1..] {
                let over = child.x() < other.x() + other.w()
                    && other.x() < child.x() + child.w()
                    && child.y() < other.y() + other.h()
                    && other.y() < child.y() + child.h();
                if over && child.w() > 1 && child.h() > 1 && other.w() > 1 && other.h() > 1 {
                    faults.push(format!("{here} {} lies over {}", name(child), name(other)));
                }
            }
            if child.as_widget_ptr() == skip {
                continue;
            }
            match child.as_group() {
                Some(inner) => walk(&inner, &here, skip, faults),
                None => {
                    let label = child.label();
                    let cut_on_purpose = child.align().contains(fltk::enums::Align::Clip)
                        && !child.align().contains(fltk::enums::Align::Wrap)
                        && child.tooltip().is_some();
                    if !label.is_empty() && !label.starts_with('@') && !cut_on_purpose {
                        fltk::draw::set_font(child.label_font(), child.label_size());
                        let (text, _) = fltk::draw::measure(&label, false);
                        let lines = if child.align().contains(fltk::enums::Align::Wrap) {
                            (child.h() / 18).max(1)
                        } else {
                            1
                        };
                        // A picture beside the words takes its width from them.
                        let picture = if child.align().contains(fltk::enums::Align::ImageNextToText)
                        {
                            child.image().map_or(0, |image| image.w())
                        } else {
                            0
                        };
                        if text + picture > child.w() * lines {
                            faults.push(format!(
                                "{here} {} is narrower than its label ({text})",
                                name(child)
                            ));
                        }
                    }
                }
            }
        }
    }
    let mut faults = Vec::new();
    walk(group, "", skip, &mut faults);
    faults
}

/// Looks for what does not fit, in the views a person uses most, at several window sizes:
/// `OPEN_EQMS_SNAPSHOT_DIR=<dir> cargo test -p open-eqms-desktop window_fits -- --ignored`
#[test]
#[ignore = "creates widgets; run on its own"]
fn window_fits_at_every_size() {
    let (mut demo, housing, claim, _) = sample_app();
    let _app = app::App::default().with_scheme(app::Scheme::Gtk);
    let (sender, _receiver) = app::channel::<Msg>();
    let mut ui = build_ui(sender);
    let page = |id: &str, select: Option<&str>| {
        let mut state = ViewState {
            level: 2,
            ..ViewState::default()
        };
        state.open_page(id, select.map(str::to_owned));
        state
    };
    let mut workspace = ViewState {
        level: 2,
        ..ViewState::default()
    };
    workspace.centre_on("q-0012");
    let states = [
        ("home", page("home", None)),
        ("guide", page("guidelines", Some("spc"))),
        ("chart", page("charts", Some("nonconformities_pareto"))),
        ("diagram", page("charts", Some("nonconformities_tree"))),
        ("guides", page("guidelines", None)),
        ("projectdocs", page("projectdocs", Some("pfmea"))),
        ("spc", page("spc", Some("q-0012"))),
        ("pfmea", page("pfmea", Some("q-0017"))),
        ("claims", page("claims", Some(claim.as_str()))),
        ("production", page("production", Some(housing.as_str()))),
        ("workspace", workspace),
        (
            "easy",
            ViewState {
                simple: true,
                level: friendliness::DEFAULT,
                easy_area: 1,
                easy_select: Some("q-0017".to_owned()),
                cartoons: true,
                ..ViewState::default()
            },
        ),
    ];
    let mut wrong = Vec::<String>::new();
    for (width, height) in [
        (1920, 1000),
        (1500, 860),
        (1440, 780),
        (1366, 690),
        (1280, 640),
        (1100, 620),
    ] {
        ui.window.set_size(width, height);
        for (name, state) in &states {
            refresh(&mut ui, sender, &mut demo, state);
            let root = ui.window.child(0).expect("the root layout");
            let faults = crate::snapshot::layout_faults(
                &root.as_group().expect("a column"),
                ui.page_scroll.as_widget_ptr(),
            );
            for fault in faults {
                wrong.push(format!("{width}x{height} {name}: {fault}"));
            }
        }
    }

    // Every page, with and without a record picked; every area of the easy view; the card of
    // every kind of record; the terminal view and the wide panel: at the designed size and at
    // the smallest one.
    let mut more = Vec::<(String, ViewState)>::new();
    for id in open_eqms_demo::view_model::AVAILABLE_PAGES {
        let first = demo.page(id, None).unwrap().first_row();
        for select in [None, first] {
            more.push((format!("page {id} {select:?}"), page(id, select.as_deref())));
        }
    }
    for (area, (id, _)) in open_eqms_demo::view_model::EASY_AREAS.iter().enumerate() {
        more.push((
            format!("easy {id}"),
            ViewState {
                simple: true,
                level: friendliness::DEFAULT,
                easy_area: area,
                cartoons: true,
                ..ViewState::default()
            },
        ));
    }
    for number in 1..=60 {
        let id = format!("q-{number:04}");
        let mut state = ViewState {
            level: 2,
            ..ViewState::default()
        };
        state.centre_on(&id);
        more.push((format!("workspace {id}"), state.clone()));
        state.context_wide = true;
        state.menu_hidden = true;
        more.push((format!("wide {id}"), state));
    }
    more.push((
        "terminal".to_owned(),
        ViewState {
            level: 0,
            ..ViewState::default()
        },
    ));
    for (width, height) in [(1500, 860), (1100, 620)] {
        ui.window.set_size(width, height);
        for (name, state) in &more {
            refresh(&mut ui, sender, &mut demo, state);
            let root = ui.window.child(0).expect("the root layout");
            let faults = crate::snapshot::layout_faults(
                &root.as_group().expect("a column"),
                ui.page_scroll.as_widget_ptr(),
            );
            for fault in faults {
                wrong.push(format!("{width}x{height} {name}: {fault}"));
            }
        }
    }
    for fault in wrong.iter().take(60) {
        println!("{fault}");
    }
    assert!(wrong.is_empty(), "{} thing(s) do not fit", wrong.len());
}

#[test]
#[ignore = "draws the window into image files; set OPEN_EQMS_SNAPSHOT_DIR"]
fn snapshot_the_window() {
    let directory = std::env::var("OPEN_EQMS_SNAPSHOT_DIR").expect("OPEN_EQMS_SNAPSHOT_DIR");
    let (mut demo, housing, claim, machine) = sample_app();
    // Enough records of one kind for the charts to show something.
    for (at, (name, found, what, quantity)) in [
        ("Burr on the edge", "process", "rework", 14),
        ("Scratched face", "process", "rework", 9),
        ("Wrong label", "final", "rework", 4),
        ("Bore too small", "process", "scrap", 22),
        ("Dent", "customer", "return", 3),
        ("Burr on the thread", "process", "rework", 11),
        ("Wrong material", "incoming", "return", 40),
        ("Missing clip", "final", "rework", 2),
        ("Bore too large", "process", "scrap", 18),
    ]
    .into_iter()
    .enumerate()
    {
        let month = 4 + at;
        let line = format!(
            r#"add-record nonconformity "{name}" --date=2026-{month:02}-11 --part=Part-{} --quantity={quantity} --found={found} --disposition={what}"#,
            at % 3 + 1
        );
        let output = cli::run_command(&mut demo, &cli::split_command_line(&line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    let _app = app::App::default().with_scheme(app::Scheme::Gtk);
    let (sender, _receiver) = app::channel::<Msg>();
    let mut ui = build_ui(sender);
    // Drawn at the designed size, or at OPEN_EQMS_SNAPSHOT_SIZE (as `1100x620`).
    if let Some((width, height)) = std::env::var("OPEN_EQMS_SNAPSHOT_SIZE")
        .ok()
        .and_then(|size| {
            let (width, height) = size.split_once('x')?;
            Some((width.parse().ok()?, height.parse().ok()?))
        })
    {
        ui.window.set_size(width, height);
    }
    // A window that was never shown draws nothing, so the root layout is drawn on its own,
    // with the background the window would give it.
    let mut root = ui.window.child(0).expect("the root layout");
    root.set_frame(FrameType::FlatBox);
    root.set_color(Color::Background);

    for line in [
        "add-record supplier \"Alpha Plastics\" --code=S-01 --country=SI --rating=a --ppm=120 --late=0",
        "add-record supplier \"Beta Metals\" --code=S-02 --rating=c --late=3",
        "add-record budget Tooling --period=2026 --budgeted=40000 --actual=46500",
        "add-record budget Training --period=2026 --budgeted=8000 --actual=5200",
        "add-record project \"New housing line\" --owner=Ana --due=2027-03-01 --priority=high",
    ] {
        let output = cli::run_command(&mut demo, &cli::split_command_line(line).unwrap());
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    }
    let page = |page: &str, select: Option<&str>| {
        let mut state = ViewState {
            level: 2,
            ..ViewState::default()
        };
        state.open_page(page, select.map(str::to_owned));
        state
    };
    let easy = |select: Option<&str>| ViewState {
        simple: true,
        level: friendliness::DEFAULT,
        easy_select: select.map(str::to_owned),
        ..ViewState::default()
    };
    let easy_area = |area: usize, select: Option<&str>| ViewState {
        easy_area: area,
        ..easy(select)
    };
    let mut workspace = ViewState {
        level: 2,
        ..ViewState::default()
    };
    workspace.centre_on("q-0012");
    workspace.cartoons = true;
    workspace.cartoon = 4;
    let mut past = page("risktrajectory", None);
    past.at = Some(18);
    for (name, state) in [
        (
            "easyhome",
            ViewState {
                cartoons: true,
                cartoon: 0,
                ..easy(None)
            },
        ),
        (
            "cartoonblame",
            ViewState {
                cartoons: true,
                cartoon: 4,
                ..easy(None)
            },
        ),
        (
            "cartoonpaper",
            ViewState {
                cartoons: true,
                cartoon: 18,
                ..easy(None)
            },
        ),
        (
            "cartoonaudit",
            ViewState {
                cartoons: true,
                cartoon: 33,
                ..easy(None)
            },
        ),
        (
            "cartoonboard",
            ViewState {
                cartoons: true,
                cartoon: 38,
                ..easy(None)
            },
        ),
        (
            "terminalview",
            ViewState {
                level: 0,
                cartoons: true,
                cartoon: 4,
                ..easy(None)
            },
        ),
        ("easy", easy_area(1, Some("q-0017"))),
        ("easymachines", easy_area(2, Some("asset-0002"))),
        ("easyproduction", easy_area(3, Some(housing.as_str()))),
        ("easykpi", easy_area(5, Some("actions-validated"))),
        ("easyspc", easy_area(6, Some("q-0012"))),
        ("easymsa", easy_area(7, Some("q-0015"))),
        ("easyclaims", easy_area(8, Some(claim.as_str()))),
        ("guide", page("guidelines", Some("spc"))),
        ("guides", page("guidelines", None)),
        ("projectdocs", page("projectdocs", Some("pfmea"))),
        ("claims", page("claims", Some(claim.as_str()))),
        ("easyactivity", easy_area(9, None)),
        ("activity", page("activity", None)),
        ("waste", page("waste", None)),
        ("failurecatalog", page("failurecatalog", None)),
        ("production", page("production", None)),
        ("operations", page("operations", Some(machine.as_str()))),
        ("dfmea", page("dfmea", None)),
        ("instructions", page("instructions", Some("q-0006"))),
        ("training", page("training", None)),
        ("past", past),
        ("validation", page("validation", None)),
        ("requirements", page("requirements", None)),
        ("aipilot", page("aipilot", None)),
        ("home", page("home", None)),
        ("pfmea", page("pfmea", Some("q-0017"))),
        ("riskmatrix", page("riskmatrix", None)),
        ("structure", page("pfmea-structure", Some("q-0017"))),
        ("ranking", page("pfmea-ranking", None)),
        ("spc", page("spc", Some("q-0012"))),
        ("spcgroups", page("spc-xbar3", Some("q-0012"))),
        ("msa", page("msa", Some("q-0015"))),
        ("operations", page("operations", Some("asset-0002"))),
        ("production", page("production", Some(housing.as_str()))),
        ("maintenance", page("maintenance", None)),
        ("kpi", page("kpi", Some("actions-validated"))),
        ("workspace", workspace),
        ("predictions", page("predictions", Some("q-0012"))),
        ("graph", page("graph", Some("q-0012"))),
        ("charts", page("charts", None)),
        (
            "chartpareto",
            page("charts", Some("nonconformities_pareto")),
        ),
        (
            "chartscatter",
            page("charts", Some("nonconformities_scatter")),
        ),
        ("charttree", page("charts", Some("nonconformities_tree"))),
        (
            "chartcause",
            page("charts", Some("nonconformities_causeeffect")),
        ),
        (
            "chartflow",
            page("charts", Some("nonconformities_timeline")),
        ),
        ("suppliers", page("suppliers", None)),
        ("finance", page("finance", None)),
        ("projects", page("projects", None)),
    ] {
        let started = std::time::Instant::now();
        refresh(&mut ui, sender, &mut demo, &state);
        println!("{name}: refresh {:?}", started.elapsed());
        let started = std::time::Instant::now();
        let (width, height) = (ui.window.w(), ui.window.h());
        let surface = ImageSurface::new(width, height, false);
        ImageSurface::push_current(&surface);
        surface.draw(&root, 0, 0);
        let image = surface.image();
        ImageSurface::pop_current();
        let image = image.expect("an image of the window");
        write_image(&format!("{directory}/{name}.ppm"), &image);
        println!("{name}: draw and write {:?}", started.elapsed());
    }

    // Every entry of the menu draws in the window, without a record picked and with one.
    let mut drawn = 0;
    let mut slowest = (std::time::Duration::ZERO, "");
    for id in open_eqms_demo::view_model::AVAILABLE_PAGES {
        let first = demo
            .page(id, None)
            .unwrap_or_else(|error| panic!("{id}: {error}"));
        for select in [None, first.first_row()] {
            let state = ViewState {
                page: Some(id.to_owned()),
                page_select: select.clone(),
                ..ViewState::default()
            };
            let started = std::time::Instant::now();
            refresh(&mut ui, sender, &mut demo, &state);
            let (width, height) = (ui.window.w(), ui.window.h());
            let surface = ImageSurface::new(width, height, false);
            ImageSurface::push_current(&surface);
            surface.draw(&root, 0, 0);
            let image = surface.image();
            ImageSurface::pop_current();
            assert!(image.is_some(), "{id}: nothing was drawn");
            if started.elapsed() > slowest.0 {
                slowest = (started.elapsed(), id);
            }
            drawn += 1;
        }
    }
    println!(
        "drawn: {drawn} pages, the slowest {} in {:?}",
        slowest.1, slowest.0
    );

    // The Settings dialog, drawn the same way.
    let (dialog, _) = crate::settings_dialog::build(
        crate::friendliness::Settings {
            level: 4,
            cartoons: true,
        },
        r"C:\Users\Ana\Documents\Open-EQMS\open-eqms-demo.journal",
    );
    let mut column = dialog.child(0).expect("the dialog layout");
    column.set_frame(FrameType::FlatBox);
    column.set_color(Color::Background);
    let surface = ImageSurface::new(dialog.w(), dialog.h(), false);
    ImageSurface::push_current(&surface);
    surface.draw(&column, 0, 0);
    let image = surface.image();
    ImageSurface::pop_current();
    write_image(
        &format!("{directory}/settings.ppm"),
        &image.expect("an image"),
    );

    // The Connections window, with made-up values.
    let shown = open_eqms_demo::connections::Connections::from_text(
        "mail.server=imap.example.com\nmail.user=quality@example.com\nms.site=https://example.sharepoint.com/sites/quality\nms.mail=yes\nevery=15\n",
    );
    let (dialog, _) = crate::connections_dialog::build(&shown, "Open the page and type the code.");
    let mut column = dialog.child(0).expect("the dialog layout");
    column.set_frame(FrameType::FlatBox);
    column.set_color(Color::Background);
    let surface = ImageSurface::new(dialog.w(), dialog.h(), false);
    ImageSurface::push_current(&surface);
    surface.draw(&column, 0, 0);
    let image = surface.image();
    ImageSurface::pop_current();
    write_image(
        &format!("{directory}/connections.ppm"),
        &image.expect("an image"),
    );

    // The choice of the sections of a report.
    let (dialog, _) = crate::report_dialog::build(DemoApp::report_sections());
    let mut column = dialog.child(0).expect("the dialog layout");
    column.set_frame(FrameType::FlatBox);
    column.set_color(Color::Background);
    let surface = ImageSurface::new(dialog.w(), dialog.h(), false);
    ImageSurface::push_current(&surface);
    surface.draw(&column, 0, 0);
    let image = surface.image();
    ImageSurface::pop_current();
    write_image(
        &format!("{directory}/report-choice.ppm"),
        &image.expect("an image"),
    );

    // Two dialogs of the easy view, drawn the same way.
    let sheet = demo.worksheet(Some("q-0017")).unwrap();
    for (name, label, refusal) in [
        (
            "dialog",
            "Detection",
            Some("q-0012 is already controlled by q-0015 with method spc_chart"),
        ),
        ("correction", "Correct text", None),
        ("instruction", "Instruction", None),
        ("newrisk", "New risk", None),
    ] {
        let form = sheet
            .buttons
            .iter()
            .find(|button| button.label == label)
            .and_then(|button| button.form.clone())
            .expect("a cause is selected");
        let (dialog, _) = crate::form_dialog::build(&form, refusal);
        let mut column = dialog.child(0).expect("the dialog layout");
        column.set_frame(FrameType::FlatBox);
        column.set_color(Color::Background);
        let surface = ImageSurface::new(dialog.w(), dialog.h(), false);
        ImageSurface::push_current(&surface);
        surface.draw(&column, 0, 0);
        let image = surface.image();
        ImageSurface::pop_current();
        write_image(
            &format!("{directory}/{name}.ppm"),
            &image.expect("an image"),
        );
    }

    // A form that asks for dates, and the calendar its button opens.
    let form = demo
        .easy_form(None, "Calibration", false)
        .expect("the calibration form");
    let (dialog, _) = crate::form_dialog::build(&form, None);
    let (calendar, _) = crate::calendar_dialog::build("2026-12-10");
    for (name, window) in [("dateform", dialog), ("calendar", calendar)] {
        let mut column = window.child(0).expect("the layout");
        column.set_frame(FrameType::FlatBox);
        column.set_color(Color::Background);
        let surface = ImageSurface::new(window.w(), window.h(), false);
        ImageSurface::push_current(&surface);
        surface.draw(&column, 0, 0);
        let image = surface.image();
        ImageSurface::pop_current();
        write_image(
            &format!("{directory}/{name}.ppm"),
            &image.expect("an image"),
        );
    }

    // The measuring window, after a few readings from a gauge.
    let gauge = r#"add-equipment "Digital calliper" --class=measuring_equipment"#;
    let args = open_eqms_demo::cli::split_command_line(gauge).unwrap();
    assert_eq!(
        open_eqms_demo::cli::run_command(&mut demo, &args).exit_code,
        0
    );
    let gauge = demo
        .measure_sheet("q-0012")
        .unwrap()
        .gauges
        .pop()
        .unwrap()
        .0;
    for typed in ["24,6", "25,1", "31,4"] {
        let line = demo
            .measure_line("q-0012", typed, &gauge, "2026-12-14", "LOT 7/26-311")
            .unwrap();
        let args = open_eqms_demo::cli::split_command_line(&line).unwrap();
        assert_eq!(
            open_eqms_demo::cli::run_command(&mut demo, &args).exit_code,
            0
        );
    }
    let sheet = demo.measure_sheet("q-0012").unwrap();
    let mut dialog = crate::measure_dialog::build(&sheet, "2026-12-14");
    dialog
        .message
        .set_label("recorded value 31.4 on q-0012 (measured); OUTSIDE the requirement 20-30 C");
    dialog
        .message
        .set_label_color(crate::tone_colour(open_eqms_demo::view_model::Tone::Red));
    let mut column = dialog.window.child(0).expect("the layout");
    column.set_frame(FrameType::FlatBox);
    column.set_color(Color::Background);
    let surface = ImageSurface::new(dialog.window.w(), dialog.window.h(), false);
    ImageSurface::push_current(&surface);
    surface.draw(&column, 0, 0);
    let image = surface.image();
    ImageSurface::pop_current();
    write_image(
        &format!("{directory}/measure.ppm"),
        &image.expect("an image"),
    );

    // The window of a measured study, in the middle of it.
    let line = format!(
        "measure-study \"Calliper on the quench\" --gauge={gauge} --appraisers=3 --parts=10 \
         --trials=3"
    );
    let mut session = demo.gage_session(&line, "2026-12-14").unwrap();
    for typed in ["24,6", "25,1", "24,9", "25,4"] {
        session.enter(typed).unwrap();
    }
    let dialog = crate::study_dialog::build(session);
    let mut column = dialog.window.child(0).expect("the layout");
    column.set_frame(FrameType::FlatBox);
    column.set_color(Color::Background);
    let surface = ImageSurface::new(dialog.window.w(), dialog.window.h(), false);
    ImageSurface::push_current(&surface);
    surface.draw(&column, 0, 0);
    let image = surface.image();
    ImageSurface::pop_current();
    write_image(&format!("{directory}/study.ppm"), &image.expect("an image"));

    // The same window for a gauge alone.
    let line = format!(
        "measure-type1 \"Calliper on the 25 mm master\" --gauge={gauge} --reference=25 \
         --tolerance=0.4 --readings=50"
    );
    let mut session = demo.gage_session(&line, "2026-12-14").unwrap();
    for typed in ["25,01", "25,02", "24,99"] {
        session.enter(typed).unwrap();
    }
    let dialog = crate::study_dialog::build(session);
    let mut column = dialog.window.child(0).expect("the layout");
    column.set_frame(FrameType::FlatBox);
    column.set_color(Color::Background);
    let surface = ImageSurface::new(dialog.window.w(), dialog.window.h(), false);
    ImageSurface::push_current(&surface);
    surface.draw(&column, 0, 0);
    let image = surface.image();
    ImageSurface::pop_current();
    write_image(&format!("{directory}/type1.ppm"), &image.expect("an image"));

    // And for parts judged OK or not OK.
    let line = "measure-attribute \"Surface check\" --appraisers=3 --parts=5 --trials=2";
    let mut session = demo.gage_session(line, "2026-12-14").unwrap();
    for typed in ["1", "1", "1", "0", "0", "1", "1", "0"] {
        session.enter(typed).unwrap();
    }
    let dialog = crate::study_dialog::build(session);
    let mut column = dialog.window.child(0).expect("the layout");
    column.set_frame(FrameType::FlatBox);
    column.set_color(Color::Background);
    let surface = ImageSurface::new(dialog.window.w(), dialog.window.h(), false);
    ImageSurface::push_current(&surface);
    surface.draw(&column, 0, 0);
    let image = surface.image();
    ImageSurface::pop_current();
    write_image(
        &format!("{directory}/attribute.ppm"),
        &image.expect("an image"),
    );
}

fn write_image(path: &str, image: &fltk::image::RgbImage) {
    let (data, channels) = (image.to_rgb_data(), image.depth() as usize);
    let mut file = std::fs::File::create(path).unwrap();
    write!(
        file,
        "P6
{} {}
255
",
        image.data_w(),
        image.data_h()
    )
    .unwrap();
    let pixels = data
        .chunks(channels)
        .flat_map(|pixel| &pixel[..3])
        .copied()
        .collect::<Vec<_>>();
    file.write_all(&pixels).unwrap();
}
