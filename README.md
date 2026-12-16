# Yozakura

A desktop and taskbar for Windows 11, written in Rust. Search your apps, control music and check notifications from the desktop. Use the classic theme or turn on Liquid Glass for live refraction.

**[Download Yozakura 2.0.1 for Windows x64](https://github.com/60tps/Yozakura/releases/download/v2.0.1/Yozakura-Setup-2.0.1.exe)** · [Polski](docs/PL.md) · [Français](docs/FR.md) · [Build instructions](BUILD.md)

![Yozakura setup](docs/setup.png)

## First launch

1. Close any running copy of Yozakura, including the old C# app. If you enabled its sign-in shortcut, disable it before enabling the new one.
2. Run `Yozakura-Setup-2.0.1.exe`. Setup starts in English. You can switch to Polish or French in the top right. The desktop shortcut and automatic startup are optional.
3. Choose **Open Yozakura** or launch **Yozakura 2** from Start. Press **Ctrl + Alt + Y** to change the app language, taskbar, wallpaper and colors.

Setup installs for your account only. The installer is unsigned. Compare its SHA-256 hash with the file attached to the [release](https://github.com/60tps/Yozakura/releases/tag/v2.0.1) before running it.

## Using the desktop

| Shortcut | Action |
| --- | --- |
| Ctrl + Alt + Y | Open settings |
| Ctrl + Alt + T | Switch between the Yozakura and Windows taskbars |
| Ctrl + Alt + W | Show or hide desktop widgets |
| Ctrl + Alt + P | Pause or resume the wallpaper |
| Ctrl + Alt + G | Toggle the hardware monitor |
| Win, Win + S, Win + A | Start, search, quick settings |
| Win + V, Win + N | Clipboard history, notifications |

Windows shortcuts depend on your settings. With the custom taskbar enabled, a second process restores the Windows taskbar if the desktop process exits unexpectedly.

Choose a local video in **Wallpaper**. Set your weather location and second clock in **Locations**. Neither is preconfigured on a fresh install. Music controls depend on the player’s Windows media session. CPU temperature needs a compatible sensor provider. No wallpaper, player or hardware utility is bundled.

## Privacy and removal

Settings live in `%LOCALAPPDATA%\Yozakura-Rust\settings.json`. On the first run, Yozakura can read existing settings from the older app on the same PC.

Liquid Glass samples the screen behind its panels locally. These samples are not uploaded or saved. Visible panels can appear on a stream, including notification text. Weather searches and forecasts use [Open-Meteo](https://open-meteo.com/). Clipboard and notification features use Windows permissions.

Choose **Desktop → Exit**, then remove **Yozakura 2** in Windows **Settings → Apps → Installed apps**. Your preferences remain on disk.

## Previous version

The [C# source](https://github.com/60tps/Yozakura/tree/legacy-csharp) is preserved under `legacy-csharp`. Version 2 installs separately. Run only one desktop instance at a time.
