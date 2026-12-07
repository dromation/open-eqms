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

#[test]
#[ignore = "draws the window into image files; set OPEN_EQMS_SNAPSHOT_DIR"]
fn snapshot_the_window() {
    let directory = std::env::var("OPEN_EQMS_SNAPSHOT_DIR").expect("OPEN_EQMS_SNAPSHOT_DIR");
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
    let _app = app::App::default().with_scheme(app::Scheme::Gtk);
    let (sender, _receiver) = app::channel::<Msg>();
    let mut ui = build_ui(sender);
    // A window that was never shown draws nothing, so the root layout is drawn on its own,
    // with the background the window would give it.
    let mut root = ui.window.child(0).expect("the root layout");
    root.set_frame(FrameType::FlatBox);
    root.set_color(Color::Background);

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
    let mut past = page("risktrajectory", None);
    past.at = Some(18);
    for (name, state) in [
        ("easy", easy(Some("q-0017"))),
        ("easymachines", easy_area(1, Some("asset-0002"))),
        ("easyproduction", easy_area(2, Some(housing.as_str()))),
        ("easykpi", easy_area(4, Some("actions-validated"))),
        ("easyspc", easy_area(5, Some("q-0012"))),
        ("easymsa", easy_area(6, Some("q-0015"))),
        ("easyclaims", easy_area(7, Some(claim.as_str()))),
        ("claims", page("claims", Some(claim.as_str()))),
        ("easyactivity", easy_area(8, None)),
        ("activity", page("activity", None)),
        ("dfmea", page("dfmea", None)),
        ("instructions", page("instructions", Some("q-0006"))),
        ("training", page("training", None)),
        ("past", past),
        ("validation", page("validation", Some("q-0019"))),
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

    // The Settings dialog, drawn the same way.
    let (dialog, _) = crate::settings_dialog::build(4);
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
