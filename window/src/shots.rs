//! `--screenshots <folder>`: open every screen, save a picture of each, then close. With `--demo` the
//! pictures show made-up data; without it they show the running DualLink (read-only).

use crate::app::{App, OVERVIEW, SETTINGS, TESTS};
use serde_json::json;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

type Action = Box<dyn Fn(&Rc<App>)>;

/// Wait, take a picture (if it has a name), then do the next thing.
struct Shot {
    wait_ms: u64,
    name: &'static str,
    then: Action,
}

struct Run {
    app: Rc<App>,
    queue: VecDeque<Shot>,
    log: String,
    started: Instant,
}

thread_local! {
    static RUN: RefCell<Option<Run>> = const { RefCell::new(None) };
}

fn save_png(app: &App, path: &Path) -> Result<String, String> {
    let shot = app.ui.window().take_snapshot().map_err(|e| e.to_string())?;
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), shot.width(), shot.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().and_then(|mut w| w.write_image_data(shot.as_bytes())).map_err(|e| e.to_string())?;
    Ok(format!("{}x{}", shot.width(), shot.height()))
}

fn next() {
    let wait = RUN.with(|r| r.borrow().as_ref().and_then(|run| run.queue.front().map(|s| s.wait_ms)));
    let Some(wait) = wait else {
        if let Some(mut run) = RUN.with(|r| r.borrow_mut().take()) {
            run.log += "done\n";
            if let Some(dir) = &run.app.opts.shots {
                let _ = std::fs::write(dir.join("shots.log"), &run.log);
            }
        }
        let _ = slint::quit_event_loop();
        return;
    };
    slint::Timer::single_shot(Duration::from_millis(wait), || {
        let step = RUN.with(|r| {
            let mut run = r.borrow_mut();
            let run = run.as_mut()?;
            let shot = run.queue.pop_front()?;
            if !shot.name.is_empty() {
                let dir = run.app.opts.shots.clone().unwrap_or_default();
                let note = save_png(&run.app, &dir.join(format!("{}.png", shot.name))).unwrap_or_else(|e| format!("FAILED {e}"));
                run.log += &format!("{:6.1}s  {}: {note}\n", run.started.elapsed().as_secs_f64(), shot.name);
            }
            Some((run.app.clone(), shot.then))
        });
        if let Some((app, then)) = step {
            then(&app);
        }
        next();
    });
}

pub fn run(app: &Rc<App>) {
    let Some(dir) = &app.opts.shots else { return };
    let _ = std::fs::create_dir_all(dir);
    for old in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if old.path().extension().is_some_and(|e| e == "png") {
            let _ = std::fs::remove_file(old.path());
        }
    }
    let demo = app.opts.demo;
    let mut queue: VecDeque<Shot> = VecDeque::new();
    let mut add = |wait_ms: u64, name: &'static str, then: Action| queue.push_back(Shot { wait_ms, name, then });

    add(2500, "01-overview", Box::new(|a| a.ui.window().set_size(slint::LogicalSize::new(1280.0, 800.0))));
    add(700, "01b-overview-large", Box::new(|a| a.ui.window().set_size(slint::LogicalSize::new(760.0, 540.0))));
    add(700, "01c-overview-small", Box::new(|a| {
        a.ui.window().set_size(slint::LogicalSize::new(980.0, 660.0));
        a.g().set_page(SETTINGS);
    }));
    add(700, "02-settings", Box::new(|a| a.g().set_page_to_end(1)));
    add(500, "03-settings-end", Box::new(|a| {
        a.g().set_page(OVERVIEW);
        a.open_guide("qbt");
    }));
    add(700, "04-qbittorrent-setup", Box::new(|a| a.g().set_qbt_more(true)));
    add(300, "", Box::new(|a| a.g().set_dialog_to_end(1))); // taller than the window: must scroll
    add(500, "04b-qbittorrent-different-port", Box::new(|a| a.open_guide("fdm")));
    add(700, "05-fdm-setup", Box::new(|a| a.open_more_apps()));
    add(700, "06-more-apps", Box::new(|a| {
        a.close_dialog();
        a.g().set_page(TESTS);
    }));
    add(700, "07-tests", Box::new(move |a| {
        a.run_check();
        if demo {
            a.start_speed_test(); // the demo can run a pretend test
        }
    }));
    add(1200, "07a-tests-running", Box::new(|_| {}));
    add(if demo { 4500 } else { 5500 }, "07b-tests-results", Box::new(|a| a.g().set_page_to_end(2)));
    add(500, "08-traffic-check", Box::new(move |a| {
        a.g().set_page(OVERVIEW);
        if demo {
            a.check_updates(); // the demo always has an update to show
        }
    }));
    if demo {
        add(1000, "09-update", Box::new(|a| a.close_dialog()));
    }
    add(100, "", Box::new(|a| a.toast("Copied 127.0.0.1", false)));
    add(500, "10-toast", Box::new(|a| a.ui.invoke_set_dark(!a.ui.invoke_is_dark())));
    add(1000, "11-overview-other-theme", Box::new(|a| a.g().set_page(SETTINGS)));
    add(700, "12-settings-other-theme", Box::new(|a| a.g().set_page(TESTS)));
    add(700, "12b-tests-other-theme", Box::new(|a| a.g().set_page(OVERVIEW)));
    if demo {
        add(300, "", Box::new(|a| a.ask_remove_app("fdm")));
        add(700, "13-remove-app", Box::new(|a| {
            a.close_dialog();
            // more of everything: four connections, every app, and a data limit
            a.save_now(json!({"extra": ["Wi-Fi", "Ethernet 3"], "quota_mb": 500, "jd": true, "firefox": true, "other": true,
                              "added_apps": ["qbt", "fdm", "jd", "idm", "firefox", "other"]}), |_| {});
        }));
        add(2000, "14-four-connections", Box::new(|a| a.power_clicked()));
        add(2000, "15-off", Box::new(|a| {
            // what a new install looks like: no apps
            a.save_now(json!({"added_apps": [], "extra": [], "quota_mb": 0, "qbt_auto": false, "fdm": false, "jd": false, "firefox": false, "other": false}), |_| {});
        }));
        add(2000, "16-no-apps", Box::new(|_| {}));
    }
    let log = format!("DualLinkWindow {} - {}\n", duallink_common::VERSION, if demo { "demo data" } else { "the running DualLink" });
    RUN.with(|r| *r.borrow_mut() = Some(Run { app: app.clone(), queue, log, started: Instant::now() }));
    next();
}
