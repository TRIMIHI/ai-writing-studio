//! F02 S01 probe: exact text input and undo in a plain multiline editor.
//! The CI harness types Unicode text into this window with real Windows
//! keyboard input (SendInput), so the text goes through winit and egui the
//! same way a user's typing does. Two marker characters steer the probe:
//! U+23F8 (checkpoint) prints the text so far; U+23F9 (stop) prints the final
//! text and closes the window. Text is printed as UTF-8 hex so the log is
//! exact. Output lines start with `F02S01`.

use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;

const CHECKPOINT: char = '\u{23F8}';
const STOP: char = '\u{23F9}';
const READY_AFTER_FRAMES: u64 = 30;
const WATCHDOG: Duration = Duration::from_secs(150);

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

struct Probe {
    started: Instant,
    frames: Arc<AtomicU64>,
    text: String,
    last_len: usize,
    checkpoints: u32,
    ready: bool,
    done: bool,
    edits: u64,
}

impl eframe::App for Probe {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let n = self.frames.fetch_add(1, Ordering::SeqCst) + 1;
        let ctx = ui.ctx().clone();
        if n == 1 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            println!("F02S01 FIRST_FRAME ms={}", self.started.elapsed().as_millis());
        }
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label("AI Writing Studio F02 probe");
            let out = egui::TextEdit::multiline(&mut self.text)
                .id_salt("f02-editor")
                .desired_width(f32::INFINITY)
                .desired_rows(12)
                .show(ui);
            if !out.response.has_focus() {
                out.response.request_focus();
            }
            if n.is_multiple_of(60) && !self.ready {
                println!("F02S01 FOCUS frame={} has_focus={}", n, out.response.has_focus());
            }
            if n >= READY_AFTER_FRAMES && !self.ready && out.response.has_focus() {
                self.ready = true;
                println!("F02S01 READY frame={n} ms={}", self.started.elapsed().as_millis());
            }
        });
        let len = self.text.chars().count();
        if len != self.last_len {
            self.edits += 1;
            self.last_len = len;
            if self.text.ends_with(CHECKPOINT) {
                self.checkpoints += 1;
                println!("F02S01 CHECKPOINT n={} chars={} hex={}", self.checkpoints, len, hex(&self.text));
            }
            if self.text.ends_with(STOP) && !self.done {
                self.done = true;
                println!("F02S01 FINAL chars={} edits={} hex={}", len, self.edits, hex(&self.text));
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
        }
        ctx.request_repaint();
    }
}

fn main() -> ExitCode {
    println!("F02S01 START");
    let frames = Arc::new(AtomicU64::new(0));
    let watched = Arc::clone(&frames);
    std::thread::spawn(move || {
        std::thread::sleep(WATCHDOG);
        println!("F02S01 WATCHDOG frames={}", watched.load(Ordering::SeqCst));
        std::process::exit(3);
    });
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("F02 S01 probe")
            .with_inner_size([640.0, 360.0]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let app_frames = Arc::clone(&frames);
    let result = eframe::run_native(
        "f02-s01-probe",
        options,
        Box::new(move |_cc| {
            Ok(Box::new(Probe {
                started: Instant::now(),
                frames: app_frames,
                text: String::new(),
                last_len: 0,
                checkpoints: 0,
                ready: false,
                done: false,
                edits: 0,
            }))
        }),
    );
    match result {
        Ok(()) => {
            println!("F02S01 RESULT closed");
            ExitCode::SUCCESS
        }
        Err(e) => {
            println!("F02S01 RESULT error={e}");
            ExitCode::from(2)
        }
    }
}
