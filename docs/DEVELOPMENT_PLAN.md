# Development plan

## Milestone 1 — Rust movement prototype
- [x] Create the Rust project structure.
- [x] Add a Macroquad game loop.
- [x] Add a temporary cube player and block platforms.
- [x] Add touch joystick and jump button.
- [x] Add keyboard fallback for desktop testing.
- [ ] Verify compilation and gameplay on a desktop target.
- [ ] Build and test on a real Android device.

## Milestone 2 — Basic platform gameplay
- Add proper platform collision (including landing on raised platforms).
- Add camera behavior and a test room.
- Tune movement, jump height, and touch-control response.
- Add pause and restart.

## Milestone 3 — Replace placeholders
- Import original hand-drawn character and environment art.
- Add animation states and sound.
- Preserve the placeholder test scene as a developer test level.

## Project rules
- This repository is independent from BlockForge Studio.
- Keep platform-specific build configuration isolated.
- Do not add production art before the basic movement test is stable.
