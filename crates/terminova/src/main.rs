use std::io::{self, Write};
use std::time::{Duration, Instant};

use base64::Engine;
use crossterm::cursor::{self, Hide};
use crossterm::event::Event;
use crossterm::event::{KeyCode, KeyEventKind};
use crossterm::terminal::{
    Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use crossterm::{event, execute, queue};
use image::{ImageBuffer, Rgba};

use terminova_core::{Pet, PetState};

use base64::engine::general_purpose::STANDARD as BASE64;
use terminova_assets::{load_glb, test_cube};
use terminova_render::HeadlessRenderer;

fn supports_kitty() -> bool {
    let term = std::env::var("TERM").unwrap_or_default().to_lowercase();
    let term_program = std::env::var("TERM_PROGRAM")
        .unwrap_or_default()
        .to_lowercase();
    std::env::var_os("KITTY_WINDOW_ID").is_some()
        || term.contains("kitty")
        || term_program.contains("ghostty")
}

fn encode_png_base64(img: &ImageBuffer<Rgba<u8>, Vec<u8>>) -> io::Result<String> {
    let mut png_bytes = Vec::new();
    img.write_to(
        &mut io::Cursor::new(&mut png_bytes),
        image::ImageFormat::Png,
    )
    .map_err(io::Error::other)?;
    Ok(BASE64.encode(png_bytes))
}

fn write_kitty_frame<W: Write>(out: &mut W, b64_png: &str, rows: u16) -> io::Result<()> {
    let chunk_size = 4096;
    let bytes = b64_png.as_bytes();
    let total_chunk = bytes.len().div_ceil(chunk_size);

    for (i, chunk) in bytes.chunks(chunk_size).enumerate() {
        let more = if i + 1 < total_chunk { 1 } else { 0 };
        let payload = std::str::from_utf8(chunk).unwrap_or("");
        if i == 0 {
            write!(
                out,
                "\x1b_Ga=T,f=100,i=1,p=1,r={},q=2,m={};{}\x1b\\",
                rows.max(1),
                more,
                payload
            )?;
        } else {
            write!(out, "\x1b_Gm={};{}\x1b\\", more, payload)?;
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
        execute!(io::stdout(), EnterAlternateScreen, Hide)?;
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
    if !supports_kitty() {
        eprintln!(
            "Terminova Phase 1: Kitty graphics  protocol not detected. \n\
            Run inside Kitty or ghostty."
        );
        return Ok(());
    }

    let model_arg = std::env::args().nth(1);
    let (label, mesh) = match model_arg {
        Some(path) => {
            let mesh = load_glb(&path).map_err(io::Error::other)?;
            (path, mesh)
        }
        None => ("test_cube".to_string(), test_cube()),
    };

    let renderer = HeadlessRenderer::new(256, 256).map_err(io::Error::other)?;
    let _guard = TerminalGuard::enter()?;

    let mut pet = Pet::new();
    let mut yaw: f32 = 0.0;
    let mut distance: f32 = 2.8;
    let mut auto_spin = false;
    let mut last_tick = Instant::now();
    let frame_interval = Duration::from_millis(33); // ~30 FPS 
    let mut need_redraw = true;

    loop {
        if event::poll(Duration::from_millis(16))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char('1') => {
                        pet.set_state(PetState::Idle);
                        need_redraw = true;
                    }
                    KeyCode::Char('2') => {
                        pet.set_state(PetState::Walk);
                        need_redraw = true;
                    }
                    KeyCode::Char('3') => {
                        pet.set_state(PetState::Walk);
                        need_redraw = true;
                    }
                    KeyCode::Char('4') => {
                        pet.set_state(PetState::Sleep);
                        need_redraw = true;
                    }
                    KeyCode::Char('t') => {
                        pet.toggle_auto();
                        need_redraw = true;
                    }
                    KeyCode::Char(' ') => {
                        auto_spin = !auto_spin;
                        need_redraw = true;
                    }
                    KeyCode::Char('a') | KeyCode::Left => {
                        auto_spin = false;
                        yaw -= 0.15;
                        need_redraw = true;
                    }
                    KeyCode::Char('d') | KeyCode::Right => {
                        auto_spin = false;
                        yaw += 0.15;
                        need_redraw = true;
                    }
                    KeyCode::Char('w') | KeyCode::Up | KeyCode::Char('+') => {
                        distance = (distance - 0.2).clamp(1.2, 8.0);
                    }
                    KeyCode::Char('s') | KeyCode::Down | KeyCode::Char('-') => {
                        distance = (distance + 0.2).clamp(1.2, 8.0);
                        need_redraw = true;
                    }
                    _ => {}
                },
                Event::Resize(_, _) => need_redraw = true,
                _ => {}
            }
        }

        // if auto_spin && last_tick.elapsed() >= frame_interval {
        //     last_tick = Instant::now();
        //     yaw += 0.06;
        //     need_redraw = true;
        // }
        //

        let elapsed = last_tick.elapsed();
        if elapsed >= frame_interval {
            last_tick = Instant::now();
            pet.update(elapsed.as_secs_f32());
            if auto_spin {
                yaw += 0.04;
            }
            need_redraw = true;
        }

        if need_redraw {
            let img = renderer.render_mesh(
                &mesh.vertices,
                &mesh.indices,
                pet.model_matrix(),
                yaw,
                distance,
            );
            let b64 = encode_png_base64(&img)?;

            let (_cols, rows) = crossterm::terminal::size()?;
            let view_rows = rows.saturating_sub(5).clamp(8, 28);
            let mode = if pet.auto_behaviour() {
                "Auto"
            } else {
                "Manual"
            };

            let mut out = io::stdout();
            queue!(out, cursor::MoveTo(2, 1), Clear(ClearType::CurrentLine))?;
            write!(
                out,
                "Terminova | {} | {} ({}) | 1-4: Idle/Walk/Jump/Sleep | T: auto | A/D: orbit | q: quit",
                label,
                pet.state(),
                mode
            )?;

            queue!(out, cursor::MoveTo(2, 3))?;
            write_kitty_frame(&mut out, &b64, view_rows)?;
            out.flush()?;
            need_redraw = false;
        }
    }

    Ok(())
}
