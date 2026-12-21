use image::{ImageBuffer, Rgba};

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

fn main() {
    let protocol = detect_protocol();
    let frame = make_frame(0, 320, 180);

    println!(
        "Welcome to Terminova - protocol: {:?}, frame: {}x{}",
        protocol,
        frame.width(),
        frame.height()
    );
}
