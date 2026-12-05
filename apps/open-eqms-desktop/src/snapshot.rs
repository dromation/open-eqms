//! A development aid, test builds only: the window draws itself into an image in memory and
//! writes it as a PPM file, so its layout can be checked without looking at anyone's screen.
//! No window is shown. Run it on its own:
//!
//! `OPEN_EQMS_SNAPSHOT_DIR=<dir> cargo test -p open-eqms-desktop snapshot -- --ignored`

use crate::{build_ui, refresh, Msg, ViewState};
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
    let _app = app::App::default().with_scheme(app::Scheme::Gtk);
    let (sender, _receiver) = app::channel::<Msg>();
    let mut ui = build_ui(sender);
    // A window that was never shown draws nothing, so the root layout is drawn on its own,
    // with the background the window would give it.
    let mut root = ui.window.child(0).expect("the root layout");
    root.set_frame(FrameType::FlatBox);
    root.set_color(Color::Background);

    let page = |page: &str, select: Option<&str>| {
        let mut state = ViewState::default();
        state.open_page(page, select.map(str::to_owned));
        state
    };
    let mut workspace = ViewState::default();
    workspace.centre_on("q-0012");
    let mut past = page("risktrajectory", None);
    past.at = Some(18);
    for (name, state) in [
        ("past", past),
        ("validation", page("validation", Some("q-0019"))),
        ("home", page("home", None)),
        ("pfmea", page("pfmea", Some("q-0017"))),
        ("riskmatrix", page("riskmatrix", None)),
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
        let (data, channels) = (image.to_rgb_data(), image.depth() as usize);
        let mut file = std::fs::File::create(format!("{directory}/{name}.ppm")).unwrap();
        write!(file, "P6\n{} {}\n255\n", image.data_w(), image.data_h()).unwrap();
        let pixels = data
            .chunks(channels)
            .flat_map(|pixel| &pixel[..3])
            .copied()
            .collect::<Vec<_>>();
        file.write_all(&pixels).unwrap();
        println!("{name}: draw and write {:?}", started.elapsed());
    }
}
