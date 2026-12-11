//! F03 S01 probe: a long synthetic manuscript, loaded one chapter at a time.
//! Checks, with no real manuscript and no AI:
//! - stable chapter IDs (the manuscript is built twice and compared);
//! - search over all chapters (two independent counting methods must agree);
//! - frame cost while typing into one large chapter (the CI harness types
//!   with real Windows keyboard input; U+23F9 ends the run).
//!
//! The timings are CPU-side frame costs on a software renderer (WARP): an
//! approximation of input-to-paint, not the final measurement.
//! Output lines start with `F03S01`.

use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;

const STOP: char = '\u{23F9}';
const CHAPTERS: usize = 60;
const WORDS_PER_CHAPTER: usize = 5_000;
const OPEN_CHAPTER: usize = 30;
const SEARCH_TERM: &str = "kiếm";
const READY_AFTER_FRAMES: u64 = 30;
const WATCHDOG: Duration = Duration::from_secs(240);

const SYLLABLES: &[&str] = &[
    "trời", "đất", "kiếm", "tâm", "đạo", "người", "núi", "sông", "gió", "mây",
    "lửa", "nước", "đá", "cây", "lá", "trăng", "sao", "đêm", "ngày", "xa",
    "gần", "cổ", "trùng", "tiên", "phàm", "linh", "khí", "huyết", "thân", "hồn",
    "kiếmpháp", "một", "hai", "ba", "và", "của", "trong", "ngoài", "đi", "về",
];

struct Chapter {
    id: u64,
    title: String,
    body: String,
}

/// Deterministic xorshift generator: same seed, same manuscript.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

/// FNV-1a over the chapter's seed index and title: the ID depends only on
/// the chapter's identity, not on its text, so edits never change it.
fn chapter_id(index: usize, title: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in index.to_le_bytes().iter().chain(title.as_bytes()) {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn build_manuscript() -> Vec<Chapter> {
    let mut rng = Rng(0x5eed_1234_abcd_0001);
    (0..CHAPTERS)
        .map(|i| {
            let title = format!("Chương {}", i + 1);
            let mut body = String::with_capacity(WORDS_PER_CHAPTER * 6);
            for w in 0..WORDS_PER_CHAPTER {
                let s = SYLLABLES[(rng.next() % SYLLABLES.len() as u64) as usize];
                body.push_str(s);
                body.push(if w % 17 == 16 { '\n' } else { ' ' });
            }
            Chapter { id: chapter_id(i, &title), title, body }
        })
        .collect()
}

/// Method 1: substring matches over every chapter.
fn count_substring(chs: &[Chapter], term: &str) -> usize {
    chs.iter().map(|c| c.body.matches(term).count()).sum()
}

/// Method 2: walk characters and compare char slices (no `str::matches`).
fn count_chars(chs: &[Chapter], term: &str) -> usize {
    let t: Vec<char> = term.chars().collect();
    let mut total = 0;
    for c in chs {
        let v: Vec<char> = c.body.chars().collect();
        let mut i = 0;
        while i + t.len() <= v.len() {
            if v[i..i + t.len()] == t[..] {
                total += 1;
                i += t.len();
            } else {
                i += 1;
            }
        }
    }
    total
}

fn pct(v: &mut [f64], p: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let idx = ((p / 100.0) * (v.len() - 1) as f64).round() as usize;
    v[idx]
}

struct Probe {
    started: Instant,
    frames: Arc<AtomicU64>,
    chapter_title: String,
    chapter_id: u64,
    text: String,
    start_chars: usize,
    last_len: usize,
    last_frame: Option<Instant>,
    typing_ui_ms: Vec<f64>,
    typing_gap_ms: Vec<f64>,
    ready: bool,
    done: bool,
}

impl eframe::App for Probe {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let t0 = Instant::now();
        let n = self.frames.fetch_add(1, Ordering::SeqCst) + 1;
        let ctx = ui.ctx().clone();
        if n == 1 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        let mut focused = false;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label(format!("{} (id {:016x})", self.chapter_title, self.chapter_id));
            egui::ScrollArea::vertical().show(ui, |ui| {
                let out = egui::TextEdit::multiline(&mut self.text)
                    .id_salt("f03-chapter")
                    .desired_width(f32::INFINITY)
                    .show(ui);
                if !out.response.has_focus() {
                    out.response.request_focus();
                }
                focused = out.response.has_focus();
            });
        });
        let ui_ms = t0.elapsed().as_secs_f64() * 1000.0;
        if n == 1 {
            println!(
                "F03S01 FIRST_FRAME ms={} chapter_layout_ms={:.1}",
                self.started.elapsed().as_millis(),
                ui_ms
            );
        }
        if n >= READY_AFTER_FRAMES && !self.ready && focused {
            self.ready = true;
            println!("F03S01 READY frame={n} ms={}", self.started.elapsed().as_millis());
        }
        let len = self.text.len();
        if len != self.last_len && self.ready {
            self.typing_ui_ms.push(ui_ms);
            if let Some(prev) = self.last_frame {
                self.typing_gap_ms.push(t0.duration_since(prev).as_secs_f64() * 1000.0);
            }
            if self.text.contains(STOP) && !self.done {
                self.done = true;
                let samples = self.typing_ui_ms.len();
                println!(
                    "F03S01 TYPING frames={} ui_ms_p50={:.2} ui_ms_p95={:.2} ui_ms_max={:.2} gap_ms_p50={:.2} gap_ms_p95={:.2} chapter_chars={} typed_chars={}",
                    samples,
                    pct(&mut self.typing_ui_ms, 50.0),
                    pct(&mut self.typing_ui_ms, 95.0),
                    pct(&mut self.typing_ui_ms, 100.0),
                    pct(&mut self.typing_gap_ms, 50.0),
                    pct(&mut self.typing_gap_ms, 95.0),
                    self.text.chars().count(),
                    self.text.chars().count() as i64 - self.start_chars as i64
                );
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
        }
        self.last_len = len;
        self.last_frame = Some(t0);
        ctx.request_repaint();
    }
}

fn main() -> ExitCode {
    println!("F03S01 START");
    let frames = Arc::new(AtomicU64::new(0));
    let watched = Arc::clone(&frames);
    std::thread::spawn(move || {
        std::thread::sleep(WATCHDOG);
        println!("F03S01 WATCHDOG frames={}", watched.load(Ordering::SeqCst));
        std::process::exit(3);
    });

    let t = Instant::now();
    let a = build_manuscript();
    let build_ms = t.elapsed().as_millis();
    let b = build_manuscript();
    let ids_stable = a.iter().zip(&b).all(|(x, y)| x.id == y.id && x.body == y.body);
    let mut ids: Vec<u64> = a.iter().map(|c| c.id).collect();
    ids.sort_unstable();
    ids.dedup();
    let total_chars: usize = a.iter().map(|c| c.body.chars().count()).sum();
    let total_bytes: usize = a.iter().map(|c| c.body.len()).sum();
    println!(
        "F03S01 MANUSCRIPT chapters={} words={} chars={} bytes={} build_ms={} ids_stable={} ids_unique={}",
        a.len(),
        CHAPTERS * WORDS_PER_CHAPTER,
        total_chars,
        total_bytes,
        build_ms,
        ids_stable,
        ids.len() == a.len()
    );
    let t = Instant::now();
    let m1 = count_substring(&a, SEARCH_TERM);
    let s1 = t.elapsed().as_secs_f64() * 1000.0;
    let t = Instant::now();
    let m2 = count_chars(&a, SEARCH_TERM);
    let s2 = t.elapsed().as_secs_f64() * 1000.0;
    println!(
        "F03S01 SEARCH term={SEARCH_TERM} substring={m1} chars={m2} agree={} substring_ms={s1:.1} chars_ms={s2:.1}",
        m1 == m2
    );
    if !ids_stable || ids.len() != a.len() || m1 != m2 {
        println!("F03S01 RESULT data_check_failed");
        return ExitCode::from(5);
    }

    let ch = a.into_iter().nth(OPEN_CHAPTER).expect("chapter exists");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("F03 S01 probe")
            .with_inner_size([800.0, 600.0]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let app_frames = Arc::clone(&frames);
    let result = eframe::run_native(
        "f03-s01-probe",
        options,
        Box::new(move |_cc| {
            let len = ch.body.len();
            Ok(Box::new(Probe {
                started: Instant::now(),
                frames: app_frames,
                chapter_title: ch.title,
                chapter_id: ch.id,
                start_chars: ch.body.chars().count(),
                text: ch.body,
                last_len: len,
                last_frame: None,
                typing_ui_ms: Vec::new(),
                typing_gap_ms: Vec::new(),
                ready: false,
                done: false,
            }))
        }),
    );
    match result {
        Ok(()) => {
            println!("F03S01 RESULT closed");
            ExitCode::SUCCESS
        }
        Err(e) => {
            println!("F03S01 RESULT error={e}");
            ExitCode::from(2)
        }
    }
}
