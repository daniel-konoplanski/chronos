; Inno Setup 6 script for Chronos. Build it with installer\build.ps1, which
; publishes the app into installer\publish and passes the version in.

#ifndef AppVersion
  #error Run installer\build.ps1, or pass /DAppVersion=x.y.z to ISCC.
#endif

#define AppName "Chronos"
#define AppExe "Chronos.exe"

[Setup]
; Never change AppId: Windows uses it to find an existing install to upgrade.
AppId={{B40BFB46-A728-45D9-ABFB-631A91378FCE}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
DefaultDirName={autopf}\{#AppName}
DisableDirPage=no
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=..\app\Chronos.App\assets\chronos.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
OutputDir=Output
OutputBaseFilename=Chronos-{#AppVersion}-setup

[Tasks]
Name: autostart; Description: "Start Chronos when Windows starts (all users)"

[Files]
Source: "publish\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"

[Registry]
Root: HKLM; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "{#AppName}"; ValueData: """{app}\{#AppExe}"""; Flags: uninsdeletevalue; Tasks: autostart
; Unticking the task on a later install removes the value an earlier install wrote.
Root: HKLM; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "{#AppName}"; Flags: deletevalue; Tasks: not autostart

[Run]
; runasoriginaluser: the tray app must not run elevated, and it logs to that user's %LOCALAPPDATA%.
Filename: "{app}\{#AppExe}"; Description: "Start Chronos now"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/F /IM {#AppExe}"; Flags: runhidden; RunOnceId: "StopChronos"
