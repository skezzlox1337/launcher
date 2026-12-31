# NEXUS Client 0.4.0 — Rust preview

A native desktop launcher shell built with Rust + egui. This is a UI prototype:
it does **not** download, install, or launch Minecraft yet.

## Requirements
- Rust toolchain (stable) with Cargo
- On Windows, Visual Studio C++ Build Tools (Desktop development with C++) may be needed for native dependencies.

## Run in development
```powershell
cargo run
```

## Build a Windows executable
Run on Windows:
```powershell
cargo build --release
```
The executable will be:
`target\release\nexus-client.exe`

## Notes
- Profiles and settings are stored using eframe's local app storage.
- No Node.js, Electron, web server, or external runtime is required.
- Cargo downloads and compiles the Rust dependencies on the first build.
- The ZIP contains source and build configuration only; it does not contain a prebuilt EXE.
- Minecraft launching, mod downloads/installation, account authentication, and Java management are not implemented in this preview.
