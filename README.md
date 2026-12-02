# Nook Desktop

Windows desktop build of **Nook — Your personal web library** (Tauri 2 + Rust).

- App UI: `src/index.html` (your original Nook file) + `src/tauri-shim.js`
- Rust shell: `src-tauri/`
- App icon source: `app-icon.png` (replace with your own 1024x1024 PNG; the build regenerates all icon sizes)

Installers are built by GitHub Actions (`.github/workflows/build.yml`) —
Actions tab -> "Build Windows installers" -> download the artifact (.msi and .exe).
