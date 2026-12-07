# Tray app

What the user sees: the tray icon, its hover text and menu, plus start-up and logging. Code: `app/Chronos.App/` (`Program.cs`, `TrayApp.cs`, `TrayText.cs`, `Log.cs`).

There's no C# test project yet, so these requirements are checked by hand. `TrayText.Build` is pure and is the first candidate for unit tests.

### TRAY-001: One copy at a time
Starting Chronos while it already runs in the same Windows session SHALL do nothing: the second copy exits at once without showing anything.
Verified by: manual: start `Chronos.exe` twice; only one tray icon appears

### TRAY-002: One tray icon
Chronos SHALL show exactly one icon in the notification area: the static Chronos icon (an hourglass on a keycap), loaded at the system's small-icon size. Right-clicking it SHALL open a menu with **Exit**.
Verified by: manual: check the icon at 100 % and 150 % display scaling, right-click it

### TRAY-003: Refresh
The hover text SHALL be rebuilt from the core's latest values every 2 s and once at start-up. (The core itself polls devices far less often; see POLL-002.)
Verified by: none

### TRAY-004: One line per device
The hover text SHALL start with the title `Chronos`, then one line per listed device: keyboards first, then mice, each group sorted by product ID.
Verified by: none

#### Scenario: keyboard and mouse
- WHEN the K2 Max is at 52 % and the M7 at 26 %, both online and not charging
- THEN the text is `Chronos` / `Keyboard: 52%` / `Mouse: 26%`

### TRAY-005: Device line
Each device line SHALL be `Keyboard:` or `Mouse:` followed by the level as `N%`, or `?` when unknown, and:
- ` (charging)` when the device is online and charging;
- ` (offline, HH:mm)` when it's offline, with the local time of its last valid reading, or just ` (offline)` if it never had one.
Verified by: none

#### Scenario: mouse asleep
- WHEN the mouse last reported 26 % at 14:05 and is now offline
- THEN its line is `Mouse: 26% (offline, 14:05)`

### TRAY-006: No devices
With no device listed, the second line SHALL be `Devices: waiting…` if at least one Keychron interface is plugged in (the device may be asleep), and `Devices: not found` otherwise.
Verified by: none

### TRAY-007: 63-character limit
The hover text SHALL never be longer than 63 characters. If it doesn't fit, the `Chronos` title SHALL be left out first; if it still doesn't fit, the text SHALL be cut to 62 characters plus `…`.
Verified by: none

### TRAY-008: Read errors
If reading the core's values fails, the hover text SHALL be `Chronos` / `Battery: error`, the error SHALL be logged, and Chronos SHALL keep running and try again on the next refresh.
Verified by: none

### TRAY-009: Exit
**Exit** SHALL hide the icon at once, stop the core's threads and end the process.
Verified by: manual: right-click → Exit; the icon disappears and `chronos.log` ends with `Exited`

### TRAY-010: Start-up failure
If the core can't be loaded or started (DLL missing, wrong interface version, start failed), Chronos SHALL show a message box with the reason and the log file's path, log the error, and exit with code 1.
Verified by: manual: rename `keychron_core.dll` and start `Chronos.exe`

### TRAY-011: Log file
Chronos SHALL log to `%LOCALAPPDATA%\Chronos\chronos.log`, with start, exit and every unhandled exception. When the file is over 1 MB it SHALL be renamed to `chronos.old.log` (replacing an older one) and a new file started. Logging SHALL never throw. Chronos SHALL write no console output.
Verified by: manual: check the log after start and Exit
