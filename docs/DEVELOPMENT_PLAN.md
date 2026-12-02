# Development plan

## First pre-alpha
- [x] Rust + Macroquad project structure.
- [x] Animated title screen and five save-slot buttons.
- [x] Independent save files per slot.
- [x] Save and restore the player's last position.
- [x] New-game cinematic prologue with touch-to-advance and skip.
- [x] Touch joystick and jump button.
- [x] Basic gravity, jumping and platform landing.
- [x] Android ARM64 build workflow configured.
- [ ] Confirm Rust CI passes on the latest commit.
- [ ] Confirm the Android APK artifact is generated.
- [ ] Install and test on a real Android device.

## After the pre-alpha
- Replace placeholder silhouettes and blocks with original art.
- Add background music and sound effects.
- Add a proper camera-follow system and larger test level.
- Improve collision, pause, restart and accessibility.
- Add enemies, animation states, checkpoints and chapter progression.
- Add real settings.

## Project rules
- This repository is independent from BlockForge Studio.
- Keep Rust and Macroquad for this prototype.
- Do not claim an APK is ready until GitHub Actions actually uploads it and it has been checked.
- Do not use assets copied from other games.
