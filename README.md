# Terminova

An open-source Rust terminal pet that renders a **3D anime character** (no ASCII/2D character art) directly inside compatible terminal emulators using terminal graphics protocols.

## Project Status & Roadmap

- [x] **Phase 0 — Protocol & Loop Proof:** Rust workspace skeleton cycling procedural RGBA frames via the Kitty graphics protocol (`terminova-phase0`) with flicker-free replacement, resize handling, and clean exit.
- [x] **Phase 1 — Static 3D Renderer (Current):** Headless `wgpu` GPU renderer with a WGSL 3-band anime toon/cel shader, glTF 2.0 (`.glb`) model loading (`terminova-assets`), and live camera orbit/zoom controls in Kitty.
- [ ] **Phase 2 — Actions & State Machine:** Skeletal animation clips (`idle`, `walk`, `jump`, `sleep`), mood/energy timers, and CLI/IPC triggers.
- [ ] **Phase 3 — OSS Polish:** Config file (`~/.config/terminova/config.toml`), broader protocol support (Sixel, iTerm2), and sample CC-licensed character packs.

## Architecture Overview

Terminova is structured as a Rust workspace that keeps 3D rendering decoupled from the terminal display layer:

- `terminova` — Main CLI binary handling the event loop, camera controls, and Kitty graphics display.
- `terminova-render` — Headless `wgpu` offscreen renderer with WGSL cel/toon shading and rim lighting.
- `terminova-assets` — Loads `.glb` / glTF 2.0 models (with scene-graph transforms and auto-centering) plus a built-in 3D test cube.
- `terminova-phase0` — Initial Phase 0 procedural frame loop prototype.
- `terminova-core` *(Planned — Phase 2)* — State machine, mood/energy timers, and CLI/IPC triggers.
- `terminova-term` *(Planned — Phase 3)* — Dedicated terminal capability detection and multi-protocol display backend (Kitty, Sixel, iTerm2).

## Requirements

- **Rust toolchain** (`cargo`, `rustc` 1.87+ for `wgpu` 31)
- **GPU / Graphics Driver** compatible with `wgpu` (Vulkan, Metal, or DX12)
- **Terminal emulator** supporting the Kitty graphics protocol (e.g., [Kitty](https://sw.kovidgoyal.net/kitty/) or [Ghostty](https://ghostty.org/))

## Quick Start

Clone the repository and run Terminova with a `.glb` model:

```bash
git clone https://github.com/<your-username>/terminova.git
cd terminova

# Render the included sample Duck model (or any custom .glb file)
cargo run -p terminova --release -- assets/Duck.glb

# Or run with the built-in 3D test cube
cargo run -p terminova --release
```

### Phase 1 Controls

- `A` / `D` or `Left` / `Right` — Orbit camera around the 3D model
- `W` / `S` or `Up` / `Down` (`+` / `-`) — Zoom in / out
- `Space` — Toggle auto-spin
- `q` or `Esc` — Quit cleanly and restore the terminal


### Phase 0 Controls

- `Space` — Step to the next frame
- `q` or `Esc` — Quit cleanly and restore the terminal


## Development Stages

### Phase 1 — Headless `wgpu` 3D Toon Renderer

#### Duck 3D Rendering:

https://github.com/user-attachments/assets/0d3b291e-2a84-4938-a789-c61a20fd9f1f

#### Anime Character Rendering:

https://github.com/user-attachments/assets/1d01677d-23bb-4875-bc0f-4a0182ebe62f


### Phase 0 development stage 

https://github.com/user-attachments/assets/1085a66d-7ed5-49b1-a79d-dfa99970549a

## Development & CI

Before opening a pull request, make sure formatting, lints, and tests pass:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
```


## Contributing

Contributions, ideas, and feedback are welcome as the project progresses toward Phase 1. Feel free to open an issue or submit a pull request!
