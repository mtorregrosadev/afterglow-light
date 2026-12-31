### New in 0.3.9

- **A new wallpaper, words:** type your own text and see it written in the dark, with a candle drifting over it. Ten fonts, from big ASCII letters to blackletter, and six palettes. Waiting apps light the first letters of your lines. What you type stays on your computer.
- **Two new wallpapers made by [mtorregrosadev](https://github.com/mtorregrosadev)**, each in dark, light and pastel:
  - **Meadow:** grass, daisies and dandelions swaying in the wind. Sweep the cursor through a dandelion and its seeds scatter.
  - **Sunset:** billowing clouds drifting across the whole sky, with a soft warmth that follows your cursor.
- **Your own colours, on every wallpaper.** Choose "my own colours" at the end of a wallpaper's palette menu and pick two. Corners set to match the wallpaper follow them. Each wallpaper keeps its own.
- **Slow, normal or fast.** Speed is the last choice on a wallpaper's page. Clock, dashboard and world map don't have it, as they show real time, and currents has its own "flow".
- **Community built:** wallpapers made by people from the community have their own section in Settings, with their maker's name on the page. Rings and tail light, by Ed Stark, are there too. [Make one yourself](https://github.com/wajenaqv/afterglow/blob/main/CONTRIBUTING.md#community-built).
- **Changes to three wallpapers:**
  - **Shimmer:** a waiting app now colours a patch of the sun's glitter, instead of adding a light of its own. Tall screens see more of the water.
  - **Caustics:** pool is now the default palette. It replaces natural, which looked much the same.
  - **Galaxy:** centered, with even space above and below.
- **Back in Settings goes where you came from.** The mouse's back button returns you to the wallpaper list, at the place you left it.

Thank you, [mtorregrosadev](https://github.com/mtorregrosadev), for Meadow and Sunset, and for the pull request that the speed setting and your own colours started from.

What changed before: [past releases](https://github.com/wajenaqv/afterglow/releases).

### If this version doesn't suit your PC

0.2.7 stays downloadable and reads the same settings, so going back loses nothing.

1. If you use the screensaver, switch it off first in Settings → screensaver (0.2.7 has none, and this puts back your old one). Then quit AfterGlow from its tray icon (on a Mac, its menu bar icon).
2. Download `AfterGlow_0.2.7_x64-setup.exe` (Mac: `AfterGlow_0.2.7_universal.dmg`) from the [0.2.7 release](https://github.com/wajenaqv/afterglow/releases/tag/v0.2.7) and run it over 0.3.9. If it offers to uninstall the newer version first, that's fine: leave "delete the application data" unticked.
3. Start AfterGlow. Your wallpaper, its options, apps, corners, clock and edge light are as you left them.
4. 0.2.7 will offer 0.3.9 again in the tray; nothing installs until you click it. To stop it asking, untick Settings → general → updates → "look for updates".

On a Mac, if the hover corners or the clock stop hearing the cursor after going back, allow AfterGlow again in System Settings → Privacy & Security → Accessibility (remove the old entry and add it again).

**[afterglow.heywajih.com](https://afterglow.heywajih.com)** has the install lines with a Copy button.

### Windows

Easiest: paste this into PowerShell. It downloads the installer below, installs AfterGlow for your user only (no admin) and starts it.

```powershell
irm https://raw.githubusercontent.com/wajenaqv/afterglow/main/install.ps1 | iex
```

Or download `AfterGlow_*_x64-setup.exe` below and run it. It isn't code-signed, so Windows shows "Windows protected your PC": click **More info**, then **Run anyway**. Windows may show this again even if you've let AfterGlow through before. Updating from inside AfterGlow doesn't ask.

### macOS (Apple Silicon and Intel)

Easiest: paste this into Terminal. It downloads the `.dmg` below, puts AfterGlow in Applications and opens it.

```sh
curl -fsSL https://raw.githubusercontent.com/wajenaqv/afterglow/main/install.sh | sh
```

Or download `AfterGlow_*_universal.dmg` below and drag AfterGlow to Applications. It isn't notarized by Apple, so the first time macOS says it can't check it: open **System Settings → Privacy & Security**, scroll down and click **Open Anyway**.

Want it to react to Dock badges? Switch them on in Settings → apps; macOS will ask for permission.

Quit any other live wallpaper app first, or it will cover AfterGlow.
