// src/tts.rs
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use walkdir::WalkDir;

#[derive(Clone, Debug)]
pub struct PiperVoice {
    pub name: String,
    pub path: PathBuf,
}

pub struct TtsState {
    pub active: Arc<AtomicBool>,
    pub current_line: Arc<AtomicUsize>,
    pub export_active: Arc<AtomicBool>,
    pub export_progress: Arc<AtomicUsize>,
    pub export_total: Arc<AtomicUsize>,
    pub available_voices: Vec<PiperVoice>,
    pub show_export_popup: bool,
    pub export_mode_idx: usize,
    pub export_fmt_idx: usize,
}

impl TtsState {
    pub fn new() -> Self {
        Self {
            active: Arc::new(AtomicBool::new(false)),
            current_line: Arc::new(AtomicUsize::new(usize::MAX)),
            export_active: Arc::new(AtomicBool::new(false)),
            export_progress: Arc::new(AtomicUsize::new(0)),
            export_total: Arc::new(AtomicUsize::new(0)),
            available_voices: discover_piper_voices(),
            show_export_popup: false,
            export_mode_idx: 0,
            export_fmt_idx: 0,
        }
    }

    pub fn stop(&self) {
        self.active.store(false, Ordering::SeqCst);
        self.current_line.store(usize::MAX, Ordering::SeqCst);
    }

    pub fn start_reading(&self, lines: Vec<String>, start_line: usize, model_path: PathBuf, speed: u16) {
        self.stop();
        if !model_path.exists() || lines.is_empty() {
            return;
        }

        thread::sleep(std::time::Duration::from_millis(60));

        let active = Arc::clone(&self.active);
        let current_line = Arc::clone(&self.current_line);
        active.store(true, Ordering::SeqCst);
        current_line.store(start_line, Ordering::SeqCst);

        let length_scale = (100.0 / (speed.max(50) as f32)).clamp(0.35, 2.0);
        let scale_str = format!("{:.2}", length_scale);

        thread::spawn(move || {
            // Запускаем ОДИН общий плеер aplay на всю сессию чтения (без пауз на открытие аудиоустройства)
            let Ok(mut player) = Command::new("aplay")
                .args(["-r", "22050", "-f", "S16_LE", "-t", "raw", "-"])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            else {
                active.store(false, Ordering::SeqCst);
                return;
            };

            let Some(mut player_in) = player.stdin.take() else {
                let _ = player.kill();
                active.store(false, Ordering::SeqCst);
                return;
            };

            // Канальный буфер на 1 строку вперёд (RAM pre-buffer)
            let (tx, rx) = std::sync::mpsc::sync_channel::<(usize, Vec<u8>)>(1);
            let active_synth = Arc::clone(&active);

            // Поток 1: синтезирует строки заранее в память
            thread::spawn(move || {
                for idx in start_line..lines.len() {
                    if !active_synth.load(Ordering::SeqCst) {
                        break;
                    }
                    let clean = clean_line_for_tts(&lines[idx]);
                    if clean.is_empty() {
                        continue;
                    }
                    if let Some(pcm) = synthesize_pcm(&clean, &model_path, &scale_str) {
                        if tx.send((idx, pcm)).is_err() {
                            break;
                        }
                    }
                }
            });

            // Поток 2: бесшовно скармливает готовый звук в общий aplay и двигает подсветку
            while let Ok((idx, pcm)) = rx.recv() {
                if !active.load(Ordering::SeqCst) {
                    break;
                }
                current_line.store(idx, Ordering::SeqCst);
                if player_in.write_all(&pcm).is_err() {
                    break;
                }
            }

            drop(player_in);
            let _ = player.kill();
            let _ = player.wait();
            active.store(false, Ordering::SeqCst);
            current_line.store(usize::MAX, Ordering::SeqCst);
        });
    }

    pub fn start_export(
        &self,
        chapters: Vec<(String, Vec<String>)>,
        book_title: String,
        book_author: String,
        model_path: PathBuf,
        speed: u16,
        format: String,
    ) {
        if self.export_active.load(Ordering::SeqCst) || !model_path.exists() || chapters.is_empty() {
            return;
        }

        let mut prepared: Vec<(String, String)> = Vec::new();
        let mut total_chars = 0usize;
        for (chap_title, raw_lines) in chapters {
            let mut full_text = String::new();
            for l in raw_lines {
                let clean = clean_line_for_tts(&l);
                if !clean.is_empty() {
                    full_text.push_str(&clean);
                    full_text.push('\n');
                }
            }
            if !full_text.trim().is_empty() {
                total_chars += full_text.chars().count();
                prepared.push((chap_title, full_text));
            }
        }

        if total_chars == 0 {
            return;
        }

        let length_scale = (100.0 / (speed.max(50) as f32)).clamp(0.35, 2.0);
        let scale_str = format!("{:.2}", length_scale);

        // Оцениваем ожидаемый размер сырого PCM-потока (~3200 байт на символ * length_scale)
        let est_total_bytes = ((total_chars as f32) * 3200.0 * length_scale) as usize;

        let export_active = Arc::clone(&self.export_active);
        let export_progress = Arc::clone(&self.export_progress);
        let export_total = Arc::clone(&self.export_total);

        export_active.store(true, Ordering::SeqCst);
        export_progress.store(0, Ordering::SeqCst);
        export_total.store(est_total_bytes.max(1), Ordering::SeqCst);

        thread::spawn(move || {
            let base_dir = dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("Audiobooks")
                .join(sanitize_filename(&book_title));
            let _ = std::fs::create_dir_all(&base_dir);

            let mut total_written = 0usize;

            for (i, (chap_title, full_text)) in prepared.into_iter().enumerate() {
                if !export_active.load(Ordering::SeqCst) {
                    break;
                }

                let file_name = format!("{:03}_{}.{}", i + 1, sanitize_filename(&chap_title), format);
                let out_path = base_dir.join(file_name);

                export_stream_to_audio(
                    &full_text,
                    &model_path,
                    &scale_str,
                    &out_path,
                    &format,
                    &book_title,
                    &book_author,
                    &chap_title,
                    &export_active,
                    &export_progress,
                    &export_total,
                    &mut total_written,
                );
            }

            export_active.store(false, Ordering::SeqCst);
            export_progress.store(0, Ordering::SeqCst);
            export_total.store(0, Ordering::SeqCst);
        });
    }
}

pub fn discover_piper_voices() -> Vec<PiperVoice> {
    let mut voices = Vec::new();
    let mut search_dirs = vec![PathBuf::from("/usr/share/piper-voices")];
    if let Some(data_dir) = dirs::data_local_dir() {
        search_dirs.push(data_dir.join("piper-voices"));
    }

    for dir in search_dirs {
        if !dir.exists() {
            continue;
        }
        for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("onnx") {
                let stem = p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("voice")
                    .to_string();
                voices.push(PiperVoice {
                    name: stem,
                    path: p.to_path_buf(),
                });
            }
        }
    }
    voices.sort_by(|a, b| a.name.cmp(&b.name));
    voices
}

fn clean_line_for_tts(raw: &str) -> String {
    let s = raw.strip_prefix("^:").unwrap_or(raw).replace("^f:", "");
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '[' {
            let mut digits = String::new();
            let mut closed = false;
            while let Some(&nc) = chars.peek() {
                if nc == ']' {
                    chars.next();
                    closed = true;
                    break;
                } else if nc.is_ascii_digit() {
                    digits.push(nc);
                    chars.next();
                } else {
                    break;
                }
            }
            if closed && !digits.is_empty() {
                continue;
            } else {
                out.push('[');
                out.push_str(&digits);
            }
        } else {
            out.push(c);
        }
    }
    out.trim().to_string()
}

fn synthesize_pcm(text: &str, model: &Path, scale: &str) -> Option<Vec<u8>> {
    let mut piper = Command::new("piper-tts")
        .arg("--model")
        .arg(model)
        .arg("--length_scale")
        .arg(scale)
        .arg("--output_raw")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;

    if let Some(mut stdin) = piper.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
    }

    let output = piper.wait_with_output().ok()?;
    if output.status.success() && !output.stdout.is_empty() {
        Some(output.stdout)
    } else {
        None
    }
}

fn synthesize_pcm_low_prio(text: &str, model: &Path, scale: &str) -> Option<Vec<u8>> {
    let mut piper = Command::new("piper-tts")
        .env("OMP_NUM_THREADS", "2")
        .env("OPENBLAS_NUM_THREADS", "2")
        .arg("--model")
        .arg(model)
        .arg("--length_scale")
        .arg(scale)
        .arg("--output_raw")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;

    if let Some(mut stdin) = piper.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
    }

    let output = piper.wait_with_output().ok()?;
    if output.status.success() && !output.stdout.is_empty() {
        Some(output.stdout)
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
fn export_stream_to_audio(
    text: &str,
    model: &Path,
    scale: &str,
    out_path: &Path,
    format: &str,
    title: &str,
    author: &str,
    chapter: &str,
    active: &Arc<AtomicBool>,
    progress: &Arc<AtomicUsize>,
    total: &Arc<AtomicUsize>,
    total_written: &mut usize,
) {
    let tmp_dir = if Path::new("/dev/shm").exists() {
        PathBuf::from("/dev/shm")
    } else {
        std::env::temp_dir()
    };
    let tmp_wav = tmp_dir.join(format!("rinx_exp_{}.wav", std::process::id()));

    let Ok(mut piper) = Command::new("piper-tts")
        .arg("--model")
        .arg(model)
        .arg("--length_scale")
        .arg(scale)
        .arg("--output_file")
        .arg(&tmp_wav)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return;
    };

    if let Some(mut stdin) = piper.stdin.take() {
        let text_bytes = text.as_bytes().to_vec();
        thread::spawn(move || {
            let _ = stdin.write_all(&text_bytes);
        });
    }

    let base_written = *total_written;
    let mut last_size = 0usize;

    loop {
        if !active.load(Ordering::SeqCst) {
            let _ = piper.kill();
            let _ = piper.wait();
            let _ = std::fs::remove_file(&tmp_wav);
            return;
        }

        if let Ok(meta) = std::fs::metadata(&tmp_wav) {
            last_size = meta.len() as usize;
            let cur_tot = total.load(Ordering::SeqCst);
            let capped = (base_written + last_size).min(cur_tot.saturating_sub(1));
            progress.store(capped, Ordering::SeqCst);
        }

        if let Ok(Some(_)) = piper.try_wait() {
            break;
        }
        thread::sleep(std::time::Duration::from_millis(150));
    }

    if let Ok(meta) = std::fs::metadata(&tmp_wav) {
        last_size = meta.len() as usize;
    }
    *total_written = base_written + last_size;

    if tmp_wav.exists() && last_size > 44 {
        let mut ffmpeg_cmd = Command::new("ffmpeg");
        ffmpeg_cmd
            .args(["-y", "-i"])
            .arg(&tmp_wav)
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        if format == "mp3" {
            ffmpeg_cmd.args(["-c:a", "libmp3lame", "-q:a", "4"]);
        } else {
            ffmpeg_cmd.args(["-c:a", "libvorbis", "-q:a", "4"]);
        }

        ffmpeg_cmd
            .args(["-metadata", &format!("title={}", chapter)])
            .args(["-metadata", &format!("album={}", title)])
            .args(["-metadata", &format!("artist={}", author)])
            .arg(out_path);

        if let Ok(mut ff) = ffmpeg_cmd.spawn() {
            let _ = ff.wait();
        }
    }

    let _ = std::fs::remove_file(&tmp_wav);
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim().replace(' ', "_");
    if trimmed.is_empty() {
        "book".to_string()
    } else {
        trimmed.chars().take(60).collect()
    }
}
