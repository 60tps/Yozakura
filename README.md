# Yozakura

[Polski](docs/PL.md) · [Français](docs/FR.md) · [Build from source](BUILD.md)

Yozakura puts a clock, weather and music controls on your Windows 11 desktop. You can keep the Windows menus you use and switch just the ones you want. For example, if you only want the calendar below, select **Notifications and calendar** during setup and leave the other boxes empty.

![Yozakura settings with the default colors](demo/Desktop.png)

## Which file should I download?

Look for these files under **Releases**. If you downloaded the source ZIP, follow the [build instructions](BUILD.md).

| File | What happens when you open it |
| --- | --- |
| **Yozakura-Setup.exe** | Installs for your Windows account. You choose the folder, shortcuts, panels and whether Yozakura starts when you sign in. |
| **Yozakura.exe** | Opens the portable edition's settings. Click **Start Yozakura** to put the widgets on your desktop. |
| **Yozakura-Demo.exe** | Shows six sample screens. Use the tabs or arrow keys to browse. Press Esc to close. The controls in the pictures don't change anything. |

Use Windows 11 x64 with .NET Framework 4.8. The executables are unsigned. You only need one edition running at a time.

## First launch

![English setup window](docs/Setup-en.png)

The installer creates a Start menu shortcut. The desktop shortcut and sign-in option are off by default. Leave **Launch after installation** checked to start the desktop immediately. Otherwise open Yozakura from Start and click **Start Yozakura**.

Press **Ctrl + Alt + Y** to open settings while Yozakura is running. You can also right-click the flower in the system tray.

- **Locations** starts empty. Pick a city for the weather and another for the second clock, or leave either blank. Your main clock follows Windows.
- **Wallpaper** plays a local video on the main display. Keep the file where you selected it. Choose **Windows wallpaper** to stop playback. No video is bundled.
- **Colors** lets you try a preset or enter individual hex values. Click **Apply** to save.
- **Dynamic Island** opens when you move the pointer to the top center of the screen. Media controls depend on what the player exposes to Windows.

[Colors](demo/Colors.png) · [Dynamic Island](demo/Island.png) · [Locations](demo/Locations.png)

## Windows menus

| Quick settings | Notifications |
| --- | --- |
| ![Quick settings with sample music](demo/Controls.png) | ![Calendar and sample notifications](demo/Center.png) |

In the tray menu, **Use Yozakura for Windows controls** turns the chosen group of shortcuts on or off. If you selected no groups during setup, turning it on enables all four. This is also how to enable them in the portable edition.

| Panel | Shortcut |
| --- | --- |
| Start and Search | Win or Win + S |
| Quick settings and mixer | Win + A or Win + Ctrl + V |
| Clipboard history | Win + V |
| Notifications and calendar | Win + N |

Click the date to fold the calendar. Click a notification to read more. The × dismisses it in Windows too. Shift-click the taskbar clock for the Windows panel if you need an app's reply button or another action.

## If something looks empty

Windows clipboard history needs to be enabled in **Settings → System → Clipboard**. Only enable it if you want Windows to keep copied items. Windows also needs to allow notification access. Some monitors don't expose brightness controls. Temperature readings depend on the hardware and optional software such as Core Temp, which is not included.

## What stays on your computer?

Settings, saved palettes, video paths, app indexes and logs go into a local folder. The portable and installed editions keep separate profiles. The portable edition still writes settings to your Windows account.

| Edition | Profile |
| --- | --- |
| Installed | `%LOCALAPPDATA%\YozakuraInstalled` |
| Portable | `%LOCALAPPDATA%\YozakuraPublic` |

Keep those folders private. Before reporting a problem, remove personal paths and message previews from screenshots or logs.

City searches send your query to [Open-Meteo Geocoding](https://open-meteo.com/en/docs/geocoding-api). Forecasts use your chosen coordinates and time zone with [Open-Meteo](https://open-meteo.com/). No city is selected for you.

## Removing Yozakura

If you enabled the animated cursor or floating taskbar, switch them off first. Choose **Exit** from the tray. For the installed edition, go to **Windows Settings → Apps → Installed apps → Yozakura → Uninstall**. For the portable edition, remove the executable. Your profile stays on disk so you can reuse it later.

To change the installed panel selection, uninstall and run setup again. The tray switch controls the whole selection.

[Version 0.1.0 release notes](RELEASES.md) · [Reporting a bug](CONTRIBUTING.md)

