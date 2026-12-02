# VARETHS: THE LAST DAWN

A 2D dark-fantasy adventure game. This repository contains the Android-first game project, kept completely separate from BlockForge Studio.

## Current prototype

The first milestone is a playable Rust prototype made with Macroquad:
- A cube player and cube platforms.
- Touch joystick and jump button for Android.
- Keyboard controls for desktop testing.
- Basic gravity, jumping, and platform collision.

## Technology
- Rust
- Macroquad 0.4

## Run locally
Install Rust, then run:

```sh
cargo run
```

## Project structure

- `src/`: game source code.
- `assets/`: art, audio, and other game assets.
- `docs/`: design notes and development milestones.

Android packaging and device testing will be added as a separate milestone after the desktop prototype is verified.
