# Terminova

An open-source Rust terminal pet that renders a 3D anime character (no ASCII/2D character art) inside compatible terminal emulators using terminal graphics protocols.


## Architecture Overview

Terminova is structured to keep the 3D renderer decoupled from the terminal display layer:

- `terminova-core` — State machine, mood/energy timers, and CLI/IPC triggers.
- `terminova-assets` — Loads rigged `.glb` models, textures, and animation clips.
- `terminova-render` — Evaluates skeletal transforms and renders offscreen RGBA frames.
- `terminova-term` — Detects terminal capabilities and displays frames via graphics protocols.

## Requirements

- **Rust toolchain** (`cargo`, `rustc`)
- **Terminal emulator** supporting the Kitty graphics protocol (e.g., [Kitty](https://sw.kovidgoyal.net/kitty/) or [Ghostty](https://ghostty.org/)) for Phase 0 rendering.

## Quick Start

Clone the repository and run the Phase 0 prototype:

```bash
git clone https://github.com/<your-username>/terminova.git
cd terminova
cargo run -p terminova-phase0 --release
```

### Phase 0 Controls

- `Space` — Step to the next frame
- `q` or `Esc` — Quit cleanly and restore the terminal

### Phase 0 development stage 

https://github.com/user-attachments/assets/1085a66d-7ed5-49b1-a79d-dfa99970549a



## Contributing

Contributions, ideas, and feedback are welcome as the project progresses toward Phase 1. Feel free to open an issue or submit a pull request!
