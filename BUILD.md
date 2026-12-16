# Build Yozakura 2.0.1

Use Windows 11 x64, stable Rust for x86_64-pc-windows-msvc, Visual Studio C++ Build Tools, the Windows SDK and PowerShell. Run commands from the repository root.

```powershell
cargo fetch --locked
cargo test --locked
cargo build --release --locked --bin yozakura
```

Open `target\release\yozakura.exe` for the settings preview. Use `--desktop` to run the desktop, or `--quit` to close it. Preview mode can save settings. The ignored tests include interactive checks and assume a desktop session.

## Package the installer

Use WiX Toolset 3.14.1 with candle.exe and light.exe. Pass the directory containing both executables.

```powershell
.\setup\build.ps1 -WixBin 'C:\Tools\wix314'
```

The script compiles the icon and Windows version resource, builds the app, validates the per-user MSI and embeds it in a Rust setup program. It uses the dependencies fetched above and writes the package to `target\package\Yozakura-Setup-2.0.1.exe`.

Run the installer with `--preview-files` to render the setup screens in `target\views` without installing anything. For an end-to-end install and uninstall test, use a clean Windows account.

For the next release, update the Cargo version and lockfile, setup text, output names and resource versions. Give the MSI a new Product Id and a higher three-part version. Keep its UpgradeCode and component identifiers stable.
