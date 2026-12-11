//! F01 S01 probe: one window, one label, one button, one text field.
//! Prints `F01S01 ...` marker lines so a CI log can be read without a screen.
//! The window closes itself after a fixed number of frames; a watchdog
//! thread ends the process if no frame is ever drawn.

use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;

const TARGET_FRAMES: u64 = 120;
const WATCHDOG: Duration = Duration::from_secs(60);

struct Probe {
    started: Instant,
    frames: Arc<AtomicU64>,
    text: String,
    clicks: u32,
    reported: bool,
}

impl Probe {
    fn new(cc: &eframe::CreationContext<'_>, frames: Arc<AtomicU64>) -> Self {
        match cc.wgpu_render_state.as_ref() {
            Some(rs) => {
                let info = rs.adapter.get_info();
                println!(
                    "F01S01 ADAPTER backend={:?} type={:?} name={:?} driver={:?}",
                    info.backend, info.device_type, info.name, info.driver
                );
            }
            None => println!("F01S01 ADAPTER none"),
        }
        Self {
            started: Instant::now(),
            frames,
            text: "Xin chào, thế giới".to_owned(),
            clicks: 0,
            reported: false,
        }
    }
}

impl eframe::App for Probe {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let n = self.frames.fetch_add(1, Ordering::SeqCst) + 1;
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label("AI Writing Studio F01 probe");
            if ui.button("Bấm thử").clicked() {
                self.clicks += 1;
            }
            ui.text_edit_singleline(&mut self.text);
        });
        if n == 1 {
            println!("F01S01 FIRST_FRAME ms={}", self.started.elapsed().as_millis());
        }
        if n >= TARGET_FRAMES && !self.reported {
            self.reported = true;
            println!(
                "F01S01 FRAMES n={} ms={}",
                n,
                self.started.elapsed().as_millis()
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else {
            ctx.request_repaint();
        }
    }
}

fn main() -> ExitCode {
    println!("F01S01 START");
    let frames = Arc::new(AtomicU64::new(0));
    let watched = Arc::clone(&frames);
    std::thread::spawn(move || {
        std::thread::sleep(WATCHDOG);
        println!(
            "F01S01 WATCHDOG frames={}",
            watched.load(Ordering::SeqCst)
        );
        std::process::exit(3);
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("F01 S01 probe")
            .with_inner_size([480.0, 240.0]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let app_frames = Arc::clone(&frames);
    let result = eframe::run_native(
        "f01-s01-probe",
        options,
        Box::new(move |cc| Ok(Box::new(Probe::new(cc, app_frames)))),
    );
    let n = frames.load(Ordering::SeqCst);
    match result {
        Ok(()) if n >= TARGET_FRAMES => {
            println!("F01S01 RESULT ok frames={n}");
            ExitCode::SUCCESS
        }
        Ok(()) => {
            println!("F01S01 RESULT short frames={n}");
            ExitCode::from(4)
        }
        Err(e) => {
            println!("F01S01 RESULT error frames={n} error={e}");
            ExitCode::from(2)
        }
    }
}
