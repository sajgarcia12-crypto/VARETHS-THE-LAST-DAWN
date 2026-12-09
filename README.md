# VARETHS: THE LAST DAWN — 3D prototype

This branch contains the first 3D arena prototype. The original 2D project remains preserved on `main`.

## Current prototype

- Small 3D arena with a floor, perimeter walls, corner pillars and simple markings.
- Temporary capsule character.
- Third-person camera that follows the character.
- Touch joystick on the lower-left side for movement in four directions.
- Touch button on the lower-right side for jumping.
- Keyboard fallback for desktop checks (WASD or arrow keys, Space to jump).
- Lightweight geometry and no real-time shadows for the first mobile performance test.

## Technology

- Rust 2021
- Bevy 0.15
- Android ARM64 target
- Android NativeActivity packaging for compatibility with the current cargo-apk workflow.

## Test build

The workflow in `.github/workflows/rust-check.yml` runs a Rust check and then attempts to build an Android APK. The build has not yet been confirmed on a physical device.

To start it manually, open **Actions**, select **VARETHS 3D Android prototype**, choose this branch (`prototype/arena-3d-touch`), and run the workflow. If it succeeds, download the `vareths-arena3d-android` artifact from that run.

## Next steps

1. Confirm the Rust check and Android APK build.
2. Install and test on a real Android phone.
3. Tune joystick response, camera distance and performance.
4. Replace the capsule with a proper character model.
5. Add combat only after movement and camera feel reliable.
