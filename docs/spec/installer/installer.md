# Installer

The Windows installer `Chronos-<version>-setup.exe`, built by `installer/build.ps1` from `installer/chronos.iss` (Inno Setup 6).

All of these are checked by running the installer on a PC (or a VM) and then uninstalling.

### INST-001: Install location
The installer SHALL propose `C:\Program Files\Chronos` and SHALL let the user choose another folder.
Verified by: manual: run the installer; the *Select Destination Location* page shows the default and accepts another folder

### INST-002: Installs for all users
The installer SHALL ask for administrator rights and install for all users of the PC. It SHALL only run on 64-bit Windows 10 or later.
Verified by: manual: the UAC prompt appears when the installer starts

### INST-003: Nothing else to install
The installed app SHALL include the .NET runtime it needs (self-contained) and `keychron_core.dll`, so no other download is required.
Verified by: manual: install on a PC without the .NET 10 Desktop Runtime; Chronos starts

### INST-004: Start with Windows
The installer SHALL offer **Start Chronos when Windows starts (all users)**, ticked by default. When ticked, it SHALL add the value `Chronos` = `"<install folder>\Chronos.exe"` under `HKLM\Software\Microsoft\Windows\CurrentVersion\Run`. When unticked on a later install, it SHALL remove that value.
Verified by: manual: `reg query HKLM\Software\Microsoft\Windows\CurrentVersion\Run /v Chronos` after installing with the box ticked, then unticked

### INST-005: Start after installing
The last page SHALL offer to start Chronos. Chronos started from there SHALL run as the user who started the installer, not elevated.
Verified by: manual: Task Manager → Details → *Elevated* column shows "No" for Chronos.exe; the log is in that user's `%LOCALAPPDATA%\Chronos\`

### INST-006: Shortcuts and Apps entry
The installer SHALL add a **Chronos** Start menu shortcut and an entry with the Chronos icon in *Settings → Apps → Installed apps*.
Verified by: manual: check the Start menu and the Apps list after installing

### INST-007: Upgrade in place
Running the installer of a newer version SHALL replace the installed one in the same folder and keep the earlier choices (folder, Start with Windows). A running Chronos SHALL be closed before files are replaced.
Verified by: manual: install, start Chronos, run the installer again

### INST-008: Uninstall
Uninstalling SHALL stop a running Chronos, then remove the installed files, the Start menu shortcut and the `Run` value. It SHALL leave the user's log in `%LOCALAPPDATA%\Chronos\`.
Verified by: manual: uninstall from *Settings → Apps*, then check the folder, the Start menu and the `Run` value
