# BlackHole

A native Rust black hole visualization using Macroquad and a GPU ray integrator.
Light rays follow Schwarzschild null geodesics around a non-spinning black hole.
An animated thin accretion disk shows orbital motion and approximate Doppler brightening.

## Run

From this folder:

```bash
cargo run --release
```

On macOS, build a local application bundle:

```bash
sh scripts/package-macos.sh
open target/release/BlackHole.app
```

The bundle is for local use and is unsigned. OpenGL is selected explicitly on macOS because this renderer uses GLSL. Linux and Windows source builds are supported by Macroquad but have not been tested here.

## Controls

| Control | Action |
| --- | --- |
| Drag in the scene | Orbit camera |
| Scroll in the scene | Zoom |
| Edge / Inclined / Face | Viewing-angle presets |
| Sliders | Inclination, distance, exposure, time rate, mass |
| Checkboxes | Lensing, disk, stars, full or half resolution |
| Space / Pause | Pause or resume disk animation |
| R / Reset | Reset all settings and time |
| F12 | Save a PNG in this project's `captures/` folder |
| Escape | Close the simulation |

Mass is in millions of solar masses. Distance is in Schwarzschild radii (Rs).
The time-rate slider advances dimensionless simulation time (Rs/c per real second),
so mass changes the displayed physical scales rather than the normalized image.
The inspector requires a minimum window size of 900 by 780 logical pixels.

## Physics

Read [PHYSICS.md](PHYSICS.md) for equations, numerical methods, approximations, and references.
This is an educational renderer: the disk is prescribed emission, with no fluid or plasma dynamics, black hole spin, or spectral radiative transfer.

## Checks

```bash
cargo test --offline
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
```

The four physics tests check physical scales, capture around the critical impact
parameter, weak-field deflection, and orbital-frequency scaling. They exercise a
double-precision CPU reference; they do not establish precision of every GPU ray.

Capture a deterministic frame, then exit:

```bash
cargo run --release -- --capture captures/inclined.png
cargo run --release -- --capture captures/face.png --view face
cargo run --release -- --capture captures/edge.png --view edge
cargo run --release -- --capture captures/no-lensing.png --no-lensing
cargo run --release -- --capture captures/no-disk.png --no-disk
cargo run --release -- --capture captures/later.png --time 120
cargo run --example verify_captures -- captures
```

The image check tests for disk emission, a central shadow, and meaningful scene
differences across views, lensing, disk visibility, and animation time. Screenshots
still need visual review for framing and artifacts.

## Source Map

- `src/main.rs`: native window, camera, simulation state, screenshots.
- `src/controls.rs`: inspector controls and system-font fallback.
- `src/black_hole.frag`: ray integration, disk emission, background, tone mapping.
- `src/physics.rs`: physical scales and reference tests.
- `examples/verify_captures.rs`: GPU image checks.

No external images or network services are needed at runtime. Stars and disk
structure are generated procedurally. Cargo.lock records dependency versions.
