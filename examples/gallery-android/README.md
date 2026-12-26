# Android gallery

The Android app uses the same [component gallery](../gallery/ui/app.slint) as the desktop launcher. It enables touch density and connects Android's system colors, font scale, haptics, and Back gestures to Slint.

## Build and run

Install JDK 17 or 21, Android SDK Platform 36, an Android NDK, and the Rust targets for the ABIs you build. Set `JAVA_HOME` and `ANDROID_HOME`. You can also set `sdk.dir` in this directory's `local.properties`. If you have multiple NDKs, set `ANDROID_NDK_HOME` to the one `cargo-ndk` should use.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk --locked
```

From the repository root, run:

```sh
sh examples/gallery-android/gradlew -p examples/gallery-android installDebug
```

On Windows, run:

```powershell
.\examples\gallery-android\gradlew.bat -p examples/gallery-android installDebug
```

Gradle builds the Rust library and installs the app on a connected device or emulator. Use `assembleDebug` to build the APK without installing it. Add `-PgalleryAbis=x86_64` for an x86-64 emulator-only build or `-PgalleryAbis=arm64-v8a` for an ARM64-only build.

To run the same catalog on desktop:

```sh
cargo run -p material-slint-gallery
```
