<p align="center">
  <img src="docs/banners/aqua.png" alt="AQUA: a hydration agent that runs silently inside your system" width="100%">
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Download for Windows" src="https://img.shields.io/badge/download-Windows%2010%20%2F%2011-00ff41?style=for-the-badge&labelColor=000000"></a>
  <img alt="Version 1.0.0" src="https://img.shields.io/badge/version-1.0.0-00ff41?style=for-the-badge&labelColor=000000">
  <img alt="Offline" src="https://img.shields.io/badge/network-none-00ff41?style=for-the-badge&labelColor=000000">
</p>

```text
> AQUA v1.0.0 ............................ online
> host ................................... Windows 10 / 11
> mode ................................... system tray, silent
> network ................................ none
> voice .................................. neural, offline
> next signal ............................ scheduled
```

You live inside the code all day. Hours pass between keystrokes, and the body
running the operator gets forgotten. AQUA is a small program that watches the
clock, not you. It stays out of sight in the system tray. At the right moment it
surfaces in the corner of the screen: a living water bottle, one line of
dialogue spoken in a calm neural voice, and a single click to log a drink. Then
it fades back into the system.

No accounts. No cloud. No telemetry. Nothing leaves the machine.

<p align="center">
  <img src="docs/screenshots/reminder.png" alt="An AQUA reminder in the corner of the screen" width="388">
</p>

<img src="docs/banners/core-systems.png" alt="Core systems" width="100%">

| System | What it does |
|---|---|
| **Signal** | An animated bottle character with moods, a drinking animation and a goal celebration, drawn in SVG and CSS |
| **Voice** | Piper neural TTS (`en_US-joe-medium`), fully offline, on its own audio channel at -6 dB. The Windows master volume is never touched |
| **Dialogue** | 121 original lines in 8 categories, plus time-of-day and seasonal lines, with no repeats in recent history |
| **Scheduler** | Active hours, natural timing variation, idle awareness, a full-screen hold and quiet hours. Missed reminders are never replayed |
| **Tracking** | One-click logging, daily goal, streaks, 7- and 30-day history, CSV export |
| **Footprint** | About 5 MB private memory while idle in the tray. No windows exist between reminders |

Built with **Tauri 2**, a **Rust** core and a **React + TypeScript** interface.

<p align="center">
  <img src="docs/screenshots/dashboard.png" alt="AQUA dashboard" width="49%">
  <img src="docs/screenshots/statistics.png" alt="AQUA statistics" width="49%">
</p>


<img src="docs/banners/install.png" alt="Install" width="100%">

Download **`AQUA_1.0.0_x64-setup.exe`** from the
[latest release](../../releases/latest) and run it. Everything is included,
including the voice. No admin rights are needed.

> **Windows SmartScreen:** the installer is not code-signed, so Windows may show
> *"Windows protected your PC"*. Click **More info → Run anyway**, or right-click the
> file, choose **Properties**, and tick **Unblock** first.

At the end, keep **Run AQUA** ticked. On first launch AQUA opens its dashboard
and registers itself to start with Windows. From then on it starts silently in
the tray every time you sign in.

**Uninstall** from *Settings > Apps > Installed apps > AQUA*. The uninstaller
removes the startup registration. Tick "Delete the application data" to also
remove your history and settings.


<img src="docs/banners/using-aqua.png" alt="Using AQUA" width="100%">

AQUA has three surfaces: the tray icon, the reminder card and the dashboard.

<img src="docs/banners/tray-icon.png" alt="Tray icon" width="100%">

| Action | Result |
|---|---|
| Left-click / double-click | Open the dashboard |
| Right-click | Open AQUA, Pause reminders, Resume reminders, Remind me in 30 minutes, Settings, Exit AQUA |
| Hover | Today's total and the time of the next reminder |

The icon turns grey with closed eyes while reminders are paused.
Closing the dashboard never stops AQUA; only **Exit AQUA** does.
Windows may place new tray icons in the overflow menu (the `^` arrow). To keep the drop
always visible, drag it onto the taskbar, or turn it on under
*Settings > Personalization > Taskbar > Other system tray icons*.

<img src="docs/banners/reminders.png" alt="Reminders" width="100%">

A reminder shows a greeting, one line of dialogue, today's progress and three
buttons: **+150 ml**, **+250 ml** and **Snooze 10m**. The x (or Esc) dismisses it.
Hovering keeps it open; otherwise it fades out after the configured time.
Clicking the bottle opens the dashboard. Reminders never take keyboard focus.

<img src="docs/banners/dashboard.png" alt="Dashboard" width="100%">

<p align="center">
  <img src="docs/screenshots/settings.png" alt="AQUA settings" width="70%">
</p>

- **Home** - today's progress ring, quick-add (+150 / +250 / +500 / custom), next-reminder countdown, pause/resume, snooze 10/30/60 minutes, today's log with undo and delete.
- **Statistics** - today, 7- and 30-day averages, goal streak, entries, best day, and a daily chart (7 or 30 days) with a table view.
- **Settings** - everything below. Changes save instantly.


<img src="docs/banners/configuration.png" alt="Configuration" width="100%">

| Setting | Default | Notes |
|---|---|---|
| Start with Windows | on | Per-user `Run` registry entry. Turning it on also clears a "Disabled" set in Task Manager. |
| Personality | Balanced | Balanced, Playful (jokes and AI banter), Gentle (warm), Focused (short lines). |
| Minimal mode | off | Smaller card, no greeting line or progress bar. |
| Show reminders on | Main display | Or the display your mouse is on. Always placed inside that display's work area, so the taskbar is never covered, wherever it is docked. |
| Active hours | 08:30-22:00 | Overnight ranges work too (e.g. 22:00-06:00). |
| Interval | 60 min | 10-240 min. |
| Natural variation | 6 min | Each reminder moves randomly by up to this amount. |
| On-screen time | 20 s | 5-120 s. |
| Wait while I'm away | on, 5 min | If the PC has been idle that long, the reminder waits and appears 1-2 minutes after you return. |
| Don't interrupt full screen | on | Holds reminders during full-screen games, videos and presentations. |
| Quiet hours | off, 12:30-13:30 | *Show silently* (no voice or chime) or *No reminders*. |
| Sound / Speak reminders / Water chime | on | Master switch plus separate switches for voice and chime. |
| Voice | Joe (neural) | Piper voices plus every Windows voice installed. |
| Voice volume | -6 dB | About half of normal level. See *Audio* below. |
| Speaking speed | Normal | Relaxed / Normal / Brisk. |
| Daily target | 2,000 ml | A personal target, **not** medical advice; adjust it to suit you. |

<img src="docs/banners/scheduling.png" alt="How scheduling behaves" width="100%">

- Reminders happen only within active hours. After the last one of the day, the next is planned for shortly after the start time tomorrow.
- **No catch-up floods.** If the PC was asleep, hibernated or off when a reminder was due, it is not replayed. AQUA plans one new reminder a few minutes after you are back.
- **Resume** continues the normal rhythm from that moment. Missed reminders are never shown.
- **Snooze** (10/30/60 from the dashboard, 10 from a reminder, 30 from the tray) moves only the next reminder.
- Pause, snooze, the plan for the next reminder, and recently used messages are all saved, so they survive restarts.

<img src="docs/banners/audio.png" alt="Audio" width="100%">

AQUA plays speech through its own WASAPI audio session. The *Voice volume*
setting scales only AQUA's stream; the Windows master volume is never read or
changed. AQUA also appears as its own entry in the Windows volume mixer.
Speech is levelled to a consistent loudness first, so -6 dB means "about half as
loud as normal speech playback" for every voice. A newer reminder or the Stop
button cuts off any speech in progress, so voices never overlap. If speech fails,
AQUA falls back to a Windows voice, and if that fails too, the reminder still appears silently.

No sound is played while paused, during *silent* quiet hours, or when Sound or
Speak reminders is turned off.

<img src="docs/banners/the-voice.png" alt="The voice" width="100%">

AQUA uses the same engine and voice as NEO: **Piper** with the
`en_US-joe-medium` neural model. It runs fully offline and is bundled with the
installer. AQUA renders each sentence separately, trims Piper's trailing
silence, adds natural pauses, removes low rumble, and levels the loudness. This is
NEO's delivery pipeline, implemented natively, so no ffmpeg is needed.

To add more Piper voices, put a `*.onnx` + `*.onnx.json` pair from
<https://huggingface.co/rhasspy/piper-voices> into `%APPDATA%\app.aqua.companion\voices\`,
then reopen Settings.

<img src="docs/banners/your-own-messages.png" alt="Your own messages" width="100%">

AQUA ships with 121 lines across eight categories (friendly, funny,
motivational, work, playful AI, gentle health, creative and short), plus
morning, afternoon, evening and seasonal lines. Recently shown lines are not
repeated (about the last 60 reminders).

To add your own, create `%APPDATA%\app.aqua.companion\messages.custom.json`:

```json
{
  "messages": [
    { "id": "my01", "category": "funny", "text": "Hydrate like nobody's watching." },
    { "id": "my02", "category": "friendly", "time": "morning", "text": "Coffee's great. Water first?" }
  ],
  "greetings": { "any": ["Hey you."] }
}
```

Restart AQUA (tray > Exit AQUA, then start it again) to load them.


<img src="docs/banners/data-and-privacy.png" alt="Data and privacy" width="100%">

| What | Where |
|---|---|
| Settings | `%APPDATA%\app.aqua.companion\settings.json` |
| Schedule state | `%APPDATA%\app.aqua.companion\state.json` |
| Drink history | `%APPDATA%\app.aqua.companion\hydration.json` |
| Logs | `%LOCALAPPDATA%\app.aqua.companion\logs\aqua.log` |

Every file is written atomically (temp file, then rename), and the previous
version is kept as `*.bak`. A damaged file is set aside as
`*.corrupt-<time>` and AQUA restores the backup. If there is no backup it falls back to
defaults. An invalid value in `settings.json` resets only that value.
Logs contain operational events only: no message text and no intake amounts.
**Settings > Data** can export your history as CSV, open these folders, or
reset statistics.


<img src="docs/banners/troubleshooting.png" alt="Troubleshooting" width="100%">

| Problem | What to do |
|---|---|
| No tray icon | Check the overflow (`^`) area, and pin it as described above. Make sure AQUA is running (Task Manager, *AQUA*). |
| Doesn't start with Windows | Settings > *Start with Windows* on. In Task Manager > Startup apps, AQUA must be *Enabled*. Toggling the setting off and on re-registers it. |
| No voice | Check Settings > Voice and sound, and play the sample. Look for AQUA in the Windows volume mixer. A problem with the voice engine is shown under *Test* and in the log. |
| Voice too loud or quiet | Change *Voice volume*. It affects only AQUA. |
| Reminder came late | It was probably held while you were away or in full screen. That's by design; the log shows `user away` lines. |
| Want to see a reminder now | Dashboard > *Preview a reminder*, or run `AQUA.exe --preview` while AQUA is running. |
| Something else | Settings > Data > *Logs*, and look at `aqua.log`. |

Command-line switches (sent to the running instance): `--preview` shows a
reminder, `--open=stats` / `--open=settings` opens a dashboard page, and
`--autostart` starts silently (used by the startup entry).


<img src="docs/banners/build-from-source.png" alt="Build from source" width="100%">

Requirements: Windows 10/11, Node.js 20+, Rust (stable, MSVC), and the Visual Studio
Build Tools with the C++ workload. Tauri downloads NSIS automatically.

```powershell
npm install
npm run app:dev      # run with hot reload
npm run test         # Rust unit tests (scheduler, settings, storage, dialogue, audio)
npm run app:build    # release build + installer
```

The installer is written to `src-tauri\target\release\bundle\nsis\`.

Real voice check (renders `src-tauri\target\voice-full.wav` and `voice-minus6db.wav`):

```powershell
cd src-tauri; cargo test voice_pipeline -- --ignored --nocapture
```

<img src="docs/banners/project-layout.png" alt="Project layout" width="100%">

```
src/                         React UI
  components/Bottle.tsx      animated bottle character (SVG + CSS)
  components/                progress ring, bar chart, UI primitives
  dashboard/                 dashboard shell + Home / Statistics / Settings
  notify/                    the reminder card
  shared/api.ts              typed bridge to the Rust core
  styles/tokens.css          design tokens (colour, type, spacing, radii, shadows, motion)
src-tauri/src/
  main.rs                    app shell, single instance, run loop
  tray.rs                    tray icon + context menu
  startup.rs                 Windows startup registration
  scheduler.rs               reminder planning, idle/sleep/quiet-hour rules
  activity.rs                idle time + full-screen detection (Win32)
  notifier.rs                reminder window: placement, topmost, no-activate
  dashboard.rs               dashboard window
  tts/                       TTS service, Piper + Windows providers, audio playback
  dialogue/                  message library (messages.json) + selection
  hydration.rs               drink log, daily totals, stats, streaks
  settings.rs, storage.rs    validated settings, crash-safe JSON storage
  core.rs, commands.rs       shared state and IPC commands
  logging.rs                 file logging
```

Third-party licenses for the bundled voice engine are listed in
`THIRD_PARTY_NOTICES.txt`, installed next to `AQUA.exe`.
