use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use crossterm::event::{Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};

use crossterm::{cursor, event, execute, queue};
use image::{ImageBuffer, Rgba};
use std::io::{self, Write};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
enum Protocol {
    Kitty,
    Unsupported,
}

fn detect_protocol() -> Protocol {
    let term = std::env::var("TERM").unwrap_or_default().to_lowercase();
    let term_program = std::env::var("TERM_PROGRAM")
        .unwrap_or_default()
        .to_lowercase();
    let kitty_window = std::env::var_os("KITTY_WINDOW_ID").is_some();
    if kitty_window || term.contains("kitty") || term_program.contains("ghostty") {
        Protocol::Kitty
    } else {
        Protocol::Unsupported
    }
}

// Generate 4 procedural RGBA frames (Phase 0 placeholders before 3D gLTF rendering).
fn make_frame(frame_idx: usize, width: u32, height: u32) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let mut img = ImageBuffer::from_pixel(width, height, Rgba([18, 20, 32, 255]));

    // Offset x/y per frame to verify the frame loop.
    let (dx, dy, color) = match frame_idx % 4 {
        0 => (0i32, 0i32, Rgba([120, 210, 255, 255])), // idle
        1 => (10, -4, Rgba([130, 245, 190, 255])),     // walk
        2 => (16, -24, Rgba([255, 200, 110, 255])),    // jump
        _ => (6, 8, Rgba([185, 160, 255, 255])),       // sleep
    };

    let cx = (width as i32 / 2 + dx).clamp(16, width as i32 - 17);
    let cy = (height as i32 / 2 + dy).clamp(16, height as i32 - 17);
    let radius = 26i32;

    for y in (cy - radius)..=(cy + radius) {
        for x in (cx - radius)..=(cx + radius) {
            let dist2 = (x - cx).pow(2) + (y - cy).pow(2);
            if dist2 <= radius.pow(2)
                && x >= 0
                && y >= 0
                && (x as u32) < width
                && (y as u32) < height
            {
                img.put_pixel(x as u32, y as u32, color);
            }
        }
    }

    img
}

// convert PNG to base64 conversion
fn encode_png_base64(img: &ImageBuffer<Rgba<u8>, Vec<u8>>) -> io::Result<String> {
    let mut png_bytes = Vec::new();
    img.write_to(
        &mut io::Cursor::new(&mut png_bytes),
        image::ImageFormat::Png,
    )
    .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    Ok(BASE64.encode(png_bytes))
}

fn write_kitty_frames<W: Write>(
    out: &mut W,
    b64_png: &str,
    _cols: u16,
    rows: u16,
) -> io::Result<()> {
    let chunk_size = 4096;
    let bytes = b64_png.as_bytes();
    let total_chunks = (bytes.len() + chunk_size - 1) / chunk_size;

    for (i, chunk) in bytes.chunks(chunk_size).enumerate() {
        let more = if i + 1 < total_chunks { 1 } else { 0 };
        let payload = std::str::from_utf8(chunk).unwrap_or("");
        if i == 0 {
            let _ = write!(
                out,
                "\x1b_Ga=T,f=100,i=1,p=1,c={},q=2,m={};{}\x1b\\",
                rows.max(1),
                more,
                payload //std::str::from_utf8(chunk).unwrap_or("")
            );
        } else {
            let _ = write!(out, "\x1b_Gm={};{}\x1b\\", more, payload);
        }
    }
    Ok(())
}

fn cleanup_kitty<W: Write>(out: &mut W) -> io::Result<()> {
    write!(out, "\x1b_Ga=d,d=I,i=1,q=2\x1b\\")
}

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen, cursor::Hide)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let _ = cleanup_kitty(&mut out);
        let _ = execute!(out, cursor::Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

fn main() -> io::Result<()> {
    let protocol = detect_protocol();
    if matches!(protocol, Protocol::Unsupported) {
        eprintln!(
            "Terminova Phase 0: Kitty graphics protocol not detected in environment.\n\
             Run inside Kitty (or extend `detect_protocol()` to add Sixel/iTerm2 backends)."
        );
        return Ok(());
    }

    let _guard = TerminalGuard::enter()?;

    // Pre-encode 4 frames once to verify frames pacing without allocation jitter
    let frames: Vec<String> = (0..4)
        .map(|i| {
            let img = make_frame(i, 160, 160);
            encode_png_base64(&img)
        })
        .collect::<io::Result<_>>()?;

    let mut frame_idx = 0usize;
    let frame_interval = Duration::from_millis(250);
    let mut last_tick = Instant::now();
    let mut need_redraw = true;

    loop {
        if event::poll(Duration::from_millis(16))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char(' ') => {
                        frame_idx = (frame_idx + 1) % frames.len();
                        need_redraw = true;
                    }
                    _ => {}
                },
                Event::Resize(_, _) => {
                    need_redraw = true;
                }
                _ => {}
            }
        }

        if last_tick.elapsed() >= frame_interval {
            last_tick = Instant::now();
            frame_idx = (frame_idx + 1) % frames.len();
            need_redraw = true;
        }

        if need_redraw {
            let (cols, rows) = crossterm::terminal::size()?;
            let view_cols = cols.saturating_sub(4).clamp(12, 48);
            let view_rows = rows.saturating_sub(6).clamp(6, 24);

            let mut out = io::stdout();
            queue!(out, cursor::MoveTo(2, 1))?;
            let _ = write!(
                out,
                "Terminova Phase 0 | frame {}/{} | Space: step | q/Esc: quit",
                frame_idx + 1,
                frames.len()
            );
            queue!(out, cursor::MoveTo(2, 3))?;
            write_kitty_frames(&mut out, &frames[frame_idx], view_cols, view_rows)?;
            out.flush()?;
            need_redraw = false;
        }
    }

    Ok(())
}
