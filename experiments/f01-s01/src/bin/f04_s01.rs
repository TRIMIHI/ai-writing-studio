//! F04 S01 probe: can the app show every Vietnamese letter without bundled fonts?
//!
//! Modes (first argument):
//! - `installed`: use whatever fonts this build installs (the bundled egui fonts
//!   when the `bundled_fonts` feature is on, none otherwise) plus eframe's
//!   system font fallback, which asks Windows for a font per missing character.
//! - `segoe`: load Segoe UI and Consolas from the Windows fonts folder at run
//!   time as the main fonts. Nothing is bundled, so nothing is redistributed.
//!
//! The window lays out all 146 precomposed (73 lower, 73 upper) Vietnamese letters in the
//! proportional and monospace families, then reports for each family how many
//! letters have a glyph and which font serves them. Output lines start with
//! `F04S01`. Exit 0 when every letter has a glyph in both families, 4 if not.
//! In `segoe` mode the system font fallback is off, so only the two loaded
//! fonts count. Combining tone marks are reported but not judged.

use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use egui::{FontFamily, FontId};

const VI_LOWER: &str = "aáàảãạăắằẳẵặâấầẩẫậeéèẻẽẹêếềểễệiíìỉĩịoóòỏõọôốồổỗộơớờởỡợuúùủũụưứừửữựyýỳỷỹỵđ";
const SAMPLE: &str = "Tiếng Việt: Ở đây, người viết truyện gõ chữ có dấu.";
const CHECK_AT_FRAME: u64 = 20;
const WATCHDOG: Duration = Duration::from_secs(120);

fn letters() -> Vec<char> {
    let mut v: Vec<char> = VI_LOWER.chars().collect();
    let upper: Vec<char> = VI_LOWER.chars().flat_map(char::to_uppercase).collect();
    v.extend(upper);
    v
}

struct Probe {
    started: Instant,
    frames: Arc<AtomicU64>,
    verdict: Arc<AtomicU8>,
    mode: String,
    text: String,
    done: bool,
}

impl eframe::App for Probe {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let n = self.frames.fetch_add(1, Ordering::SeqCst) + 1;
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label(SAMPLE);
            ui.label(egui::RichText::new(&self.text).size(18.0));
            ui.label(egui::RichText::new(&self.text).monospace());
        });
        if n == 1 {
            println!("F04S01 FIRST_FRAME ms={} mode={}", self.started.elapsed().as_millis(), self.mode);
        }
        if n == CHECK_AT_FRAME && !self.done {
            self.done = true;
            let all = letters();
            let mut ok = true;
            for family in [FontFamily::Proportional, FontFamily::Monospace] {
                let font_id = FontId::new(18.0, family.clone());
                let (missing, served) = ctx.fonts_mut(|f| {
                    let missing: Vec<char> = all.iter().copied().filter(|c| !f.has_glyph(&font_id, *c)).collect();
                    let map = f.characters(&family).clone();
                    let mut served: Vec<String> = all
                        .iter()
                        .filter_map(|c| map.get(c).and_then(|names| names.first().cloned()))
                        .collect();
                    served.sort();
                    served.dedup();
                    (missing, served)
                });
                let missing_cp: Vec<String> = missing.iter().map(|c| format!("U+{:04X}", *c as u32)).collect();
                println!(
                    "F04S01 COVER family={:?} letters={} missing={} fonts=[{}] missing_cp=[{}]",
                    family,
                    all.len(),
                    missing.len(),
                    served.join(","),
                    missing_cp.join(" ")
                );
                if !missing.is_empty() {
                    ok = false;
                }
                // Combining tone marks (text typed as base letter + mark). Recorded, not judged.
                let marks = ['\u{0300}', '\u{0301}', '\u{0303}', '\u{0309}', '\u{0323}', '\u{0302}', '\u{0306}', '\u{031B}'];
                let missing_marks = ctx.fonts_mut(|f| marks.iter().filter(|c| !f.has_glyph(&font_id, **c)).count());
                println!("F04S01 COMBINING family={:?} marks={} missing={}", family, marks.len(), missing_marks);
            }
            println!("F04S01 VERDICT all_letters={} ms={}", ok, self.started.elapsed().as_millis());
            self.verdict.store(if ok { 1 } else { 2 }, Ordering::SeqCst);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        ctx.request_repaint();
    }
}

fn windows_font(name: &str) -> Option<Vec<u8>> {
    let dir = std::env::var_os("WINDIR").map_or_else(|| "C:\\Windows".into(), std::path::PathBuf::from);
    std::fs::read(dir.join("Fonts").join(name)).ok()
}

fn main() -> ExitCode {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "installed".to_owned());
    println!("F04S01 START mode={mode} bundled_fonts={}", cfg!(feature = "bundled_fonts"));
    if mode != "installed" && mode != "segoe" {
        println!("F04S01 RESULT bad_mode");
        return ExitCode::from(5);
    }
    let frames = Arc::new(AtomicU64::new(0));
    let watched = Arc::clone(&frames);
    std::thread::spawn(move || {
        std::thread::sleep(WATCHDOG);
        println!("F04S01 WATCHDOG frames={}", watched.load(Ordering::SeqCst));
        std::process::exit(3);
    });
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("F04 S01 probe")
            .with_inner_size([900.0, 300.0]),
        renderer: eframe::Renderer::Wgpu,
        // In segoe mode only the two loaded fonts may serve the letters.
        system_font_fallback: mode != "segoe",
        ..Default::default()
    };
    let verdict = Arc::new(AtomicU8::new(0));
    let app_verdict = Arc::clone(&verdict);
    let app_frames = Arc::clone(&frames);
    let app_mode = mode.clone();
    let result = eframe::run_native(
        "f04-s01-probe",
        options,
        Box::new(move |cc| {
            if app_mode == "segoe" {
                let mut defs = egui::FontDefinitions::empty();
                for (key, file, family) in [
                    ("segoe-ui", "segoeui.ttf", FontFamily::Proportional),
                    ("consolas", "consola.ttf", FontFamily::Monospace),
                ] {
                    match windows_font(file) {
                        Some(bytes) => {
                            println!("F04S01 LOADED file={file} bytes={}", bytes.len());
                            defs.font_data.insert(key.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
                            defs.families.entry(family).or_default().push(key.to_owned());
                        }
                        None => println!("F04S01 LOADED file={file} missing"),
                    }
                }
                cc.egui_ctx.set_fonts(defs);
            }
            let text = letters().into_iter().collect::<String>();
            Ok(Box::new(Probe {
                started: Instant::now(),
                frames: app_frames,
                verdict: app_verdict,
                mode: app_mode,
                text,
                done: false,
            }))
        }),
    );
    match result {
        Ok(()) => {
            let v = verdict.load(Ordering::SeqCst);
            println!("F04S01 RESULT closed verdict={v}");
            if v == 1 { ExitCode::SUCCESS } else { ExitCode::from(4) }
        }
        Err(e) => {
            println!("F04S01 RESULT error={e}");
            ExitCode::from(2)
        }
    }
}
