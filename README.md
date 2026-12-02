# VARETHS: THE LAST DAWN

A 2D dark-fantasy adventure made with Rust and Macroquad. This repository is independent from BlockForge Studio.

## First pre-alpha scope

- Animated title menu and five independent save slots.
- Cinematic prologue for a new save, with touch-to-advance and skip.
- Separate save data per slot, including player position.
- Basic 2D movement, gravity, jumping and block platforms.
- Touch joystick and jump button, with keyboard fallback for desktop testing.
- Android ARM64 APK build through GitHub Actions.

This is an early playable prototype, not the finished game. The protagonist and city in the prologue are temporary silhouettes, and the world still uses placeholder blocks. Music, final illustrations, enemies, full levels, camera system and settings are not implemented yet.

## Technology

- Rust 2021
- Macroquad 0.4

## Build locally

Install Rust and run:

```sh
cargo run
```

## Android pre-alpha APK

Every push to `main` runs the Rust compile check and, if it passes, attempts an Android ARM64 APK build. When successful, open the repository's **Actions** tab, select the latest successful run, and download the `vareths-android-prealpha` artifact.

The APK is a debug-signed test build for installing on a compatible Android device. It is not a Play Store release.

## Project structure

- `src/`: game source code.
- `assets/`: future original art and audio.
- `docs/`: development notes.
