# Multiplatform plan: desktop, Android and ESP32

RustPet currently runs on desktop Linux through macroquad. This plan adds Android
and an ESP32 handheld while keeping a single shared game codebase.

## Target architecture

```
+------------------------------------------------------------+
| Shared game code                                           |
| pet, journal, achievements, weather, scenery, scene, ui,   |
| screens, art (draws in 160x200 virtual pixels only)        |
+-----------------------------+------------------------------+
                              | Platform trait
          +-------------------+-------------------+
          |                                       |
+---------+------------------+     +--------------+-------------+
| macroquad backend          |     | ESP32 backend              |
| desktop + Android          |     | framebuffer, buttons/touch,|
| (differ only in save path  |     | I2S audio, NVS/LittleFS,   |
|  and a few input details)  |     | RTC / NTP time             |
+----------------------------+     +----------------------------+
```

Only the ESP32 needs a separate backend: macroquad already builds for Android.

## Where the code stands today

| Area | Current state | Portability |
|------|---------------|-------------|
| Rendering | Every pixel goes through `View::rect` (`src/art.rs`), the only `draw_rectangle` call. No textures, fonts or shaders. | Excellent: one function to reimplement |
| Resolution | 160x200 virtual, portrait | Fits a phone well; 64 KB RGB565 framebuffer on ESP32 |
| Alpha | Some translucent overlays: time-of-day tints, shadows, flash, text shadow, faint scenery | Needs software blending on ESP32 |
| Game logic | `pet`, `journal`, `achievements`, `weather`, `scenery` use macroquad only for `Color` and `gen_range` | Easy to decouple |
| Maths | Mostly `f32` (~335 uses), some `f64` (~25) | Fine on ESP32/S3 (has an FPU); avoid the ESP32-C3 |
| Audio | Synthesised at startup at 44.1 kHz into f32 buffers, then WAV, then a macroquad `Sound`. Day loop ~16 s (~4 MB including the WAV); night loop is longer | Fine on desktop/Android; too big for ESP32 without PSRAM |
| Saving | JSON via `std::fs` under `XDG_DATA_HOME` / `HOME`, written atomically | Broken on Android (no such env vars); needs a storage backend on ESP32 |
| Save timing | Saves after care actions, death and quit only | Android kills apps with no quit event; ESP32 can lose power at any moment |
| Time | `SystemTime::now()` drives offline decay | ESP32 needs an RTC or NTP |
| Input | Mouse clicks plus keyboard shortcuts (B/G/H/A/O/S, Esc, Up/Down/Enter/Space) | Needs touch-only and button-only paths |

## Phase 1: groundwork on desktop (benefits every target) - done

Implemented: saves every 15 s and on minimise/focus loss (miniquad's
`window_minimized_event`, which is also Android's Pause); every journal
screen's footer is a back button, with tap-to-scroll arrows on long lists; a
keyboard cursor covers every control on every screen with Up/Down/Select/Back.

No new platforms yet: everything here can be tested with `make run` and `make test`.

1. **Save on a timer.** Save the pet every ~30 s while playing, and immediately
   when the window is minimised or loses focus (where the backend reports it).
2. **Touch-friendly navigation.** Make every screen closable with a tap. Most
   already have a footer; check that none rely on Escape alone. Make the care
   actions reachable by tapping directly, not just through Up/Down/Enter.
3. **Three-button play.** Check that the whole game works with only
   Up / Down / Select (plus an optional Back). This becomes the ESP32 control
   scheme if it has no touchscreen.

**Done when:** the game is fully playable with only the mouse, and also with
only the arrow keys + Enter, and killing the process mid-game loses at most
~30 s of progress.

## Phase 2: Android build - built, awaiting a device test

Implemented: `make android` (a container image on top of `notfl3/cargo-apk`
with current Rust; see `android/`), the save folder from
`Activity.getFilesDir()` over JNI (`src/platform.rs`), the back button
(`KeyCode::Back`; on the game screen it calls `moveTaskToBack`, since
miniquad can't quit on Android). Found along the way:

- `cargo-quad-apk` 0.1.4 (the latest) embeds a 2022 Cargo library that can't
  read edition 2024 manifests or version 4 lockfiles. `android/build.sh` builds
  a staging copy marked edition 2021 with a version 3 lockfile.
- macroquad runs the game loop only while there is a drawing surface, so a
  backgrounded app stops running. A wall-clock gap of more than 5 s between
  frames is now applied as time away (`Pet::catch_up`), which also covers a
  laptop going to sleep.
- The pause save relies on a frame running between `onPause` and the surface
  being destroyed. That should normally happen; check it on a device. The
  15 s autosave is the fallback.

Still to do: step 5, testing on a real device.

1. Set up the build with the `cargo-quad-apk` Docker image. Add a
   `make android` target to the `Makefile`.
2. **Save path.** On Android, have `data_file` (`src/save.rs`) return the app's
   internal storage folder (`/data/data/<package>/files`), either hard-coded from
   the package name or fetched with a small JNI call. Use
   `#[cfg(target_os = "android")]` for now; it moves behind the platform trait in
   Phase 3.
3. **Back button.** Map the Android back button to the current Escape behaviour.
   Check which `KeyCode` the macroquad version in use reports for it.
4. **Lifecycle.** Confirm that the minimise save from Phase 1 fires when the
   app is backgrounded.
5. Test on a real device: taps on the pet and buttons, audio, offline decay
   after a force-stop.

**Later, optional:** "your pet needs you" notifications through Android's
notification and alarm APIs (JNI). Offline decay already handles time away, so
this is polish, not a requirement.

**Done when:** a sideloaded APK plays a full egg-to-adult lifecycle, survives
being killed, and decays correctly after time away.

## Phase 3: platform abstraction refactor

Still desktop/Android only: this phase changes structure, not behaviour.

1. **Own the basic types.** Replace macroquad's `Color`, `Rect` and `Vec2` in
   shared code with small local types (or `glam` directly), and convert at the
   backend boundary.
2. **Own the randomness.** Replace `macroquad::rand::gen_range` (used in `pet.rs`
   and `ui.rs`) with a tiny seeded random number generator, such as xorshift or
   `fastrand` with `no_std`, seeded by the platform.
3. **Introduce the platform trait**, roughly:

   ```rust
   pub trait Platform {
       // drawing
       fn screen_size(&self) -> (f32, f32);
       fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color);
       fn clear(&mut self, c: Color);
       fn present(&mut self);
       // input: abstract events, not raw keys
       fn poll(&mut self) -> Input; // taps (window coords) + Up/Down/Select/Back + shortcuts
       // time
       fn now_secs(&self) -> u64;    // wall clock, for offline decay
       fn elapsed(&self) -> f64;     // monotonic, replaces get_time
       fn frame_dt(&self) -> f32;    // replaces get_frame_time
       // storage
       fn load(&self, name: &str) -> Option<Vec<u8>>;
       fn store(&mut self, name: &str, data: &[u8]) -> bool; // atomic where possible
       // audio
       fn play_sfx(&mut self, sfx: Sfx);
       fn set_music(&mut self, tune: Tune, volume: f32);
       fn quit_requested(&self) -> bool;
   }
   ```

4. **Turn the input handling into events.** Make `input.rs` read `Input`
   events instead of calling `is_key_pressed` and `is_mouse_button_pressed`
   directly.
5. **Move audio behind the trait.** Keep the note/score data and synth in shared
   code. The macroquad backend can keep pre-rendering whole loops; the ESP32
   backend will stream them (Phase 4).
6. **Move saving behind the trait.** `save.rs` keeps its JSON format, backups
   and migrations, but reads and writes through `load` and `store` instead of
   `std::fs`.
7. **Split the crate** into a workspace:
   - `rustpet-core`: shared game code, no macroquad dependency
   - `rustpet-desktop`: macroquad backend (desktop and Android)
   - `rustpet-esp32`: added in Phase 4

**Done when:** `rustpet-core` builds without macroquad, all existing tests
pass, and the desktop and Android builds behave exactly as before.

## Phase 4: ESP32 port

### Hardware

| Part | Recommendation | Notes |
|------|----------------|-------|
| MCU | **ESP32-S3 with 8 MB PSRAM** | FPU, plenty of RAM headroom. Avoid the C3 (no FPU). |
| Display | 240x320 SPI (ILI9341 or ST7789) | Draw 160x200 at 1:1 with a border, or scale 1.5x to 240x300 |
| Input | 3-4 buttons or a touchscreen | The three-button scheme from Phase 1 |
| Audio | I2S DAC/amp (e.g. MAX98357A) + small speaker | |
| Clock | DS3231 RTC, or NTP over Wi-Fi | Needed for offline decay across power-off |
| Power | LiPo + charger, if handheld | |

A cheap shortcut for prototyping is a "Cheap Yellow Display" board: an ESP32
with a 320x240 touchscreen and speaker output. It is the original ESP32, not an
S3, and has no PSRAM, so streaming audio is required on it.

### Software

1. **Toolchain:** `espup` for the Xtensa Rust toolchain, `esp-idf-svc` for std
   support (keeps `serde_json`, `String`, `HashMap` etc. working with little
   change).
2. **Display:** `mipidsi` + `embedded-graphics`. Keep a 160x200 RGB565
   framebuffer (64 KB) in RAM. `fill_rect` writes into it with software alpha
   blending, and `present` pushes it to the panel over SPI, scaled as needed. At
   40 MHz SPI a 240x300 frame takes about 30 ms, so aim for 20-30 fps. Only
   redrawing changed areas is a later optimisation if needed.
3. **Audio:** stream audio instead of pre-rendering it. Generate samples a
   block at a time in an I2S callback/task at 16-22 kHz, using the same scores
   and waveforms. This changes how the synth runs, not what it sounds like.
   (With PSRAM, pre-rendering at a lower rate is a stopgap.)
4. **Storage:** a LittleFS partition mounted through esp-idf's VFS, so the
   `load`/`store` implementation is short; or NVS for the small JSON files.
5. **Time:** read the RTC at boot (or sync over NTP) for `now_secs`. Without a
   valid time, skip offline decay rather than apply a huge or negative gap.
6. **Sprites:** keep `include_str!` of `assets/sprites.txt` (14 KB). Parsing at
   boot is fine; pre-parse at build time only if boot is slow.
7. **Power saving (stretch):** dim and then turn off the backlight when idle;
   light sleep between frames; deep sleep after a long idle period. The RTC
   keeps time, and offline decay covers the gap on wake.

**Done when:** the device boots into the saved pet, plays with buttons or touch,
has sound, survives a power cycle with the correct offline decay, and runs at
20 fps or better.

## Risks and open questions

- **Display throughput** on the original ESP32 without DMA may cap the frame rate;
  only redrawing changed areas fixes it.
- **Heap fragmentation** from `serde_json` and `String` use on a board with no
  PSRAM. Watch free heap; move to `heapless`/fixed buffers only where needed.
- **Android back-button key code** and lifecycle events vary between macroquad
  and miniquad versions; check against the version in use.
- **Save compatibility:** keep the JSON format identical everywhere, so a save
  could later be moved between devices.
- **Wall-clock trust:** a device whose clock was reset or wrong can trigger huge
  offline decay. `MAX_OFFLINE` already limits this; also guard against time
  going backwards.

## Order of work

1. Phase 1: groundwork on desktop (small, low risk)
2. Phase 2: Android build (quick win, tests the touch controls)
3. Phase 3: platform refactor (structural, covered by existing tests)
4. Phase 4: ESP32 port (hardware-dependent)
