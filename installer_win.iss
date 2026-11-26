; Inno Setup installer script for QC Bench (Windows x64)
; Installs per-user under %LOCALAPPDATA%\Programs\QC Bench so no UAC admin prompt
; is required and the in-app self-updater can update cleanly in place.

#ifndef AppVersion
  #define AppVersion "1.0.0"
#endif

[Setup]
AppId={{7A9B4C22-8E11-4A9F-B2D4-2026C9B8E402}
AppName=QC Bench
AppVersion={#AppVersion}
AppVerName=QC Bench {#AppVersion}
AppPublisher=Al Anderson
AppPublisherURL=https://skcalanderson2.github.io/qc_bench/
AppSupportURL=https://github.com/skcalanderson2/qc_bench/issues
AppUpdatesURL=https://github.com/skcalanderson2/qc_bench/releases
DefaultDirName={localappdata}\Programs\QC Bench
DefaultGroupName=QC Bench
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=QC-Bench-{#AppVersion}-windows-x64-setup
SetupIconFile=build\QC-Bench.ico
UninstallDisplayIcon={app}\QC Bench.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "dist\QC Bench\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\QC Bench"; Filename: "{app}\QC Bench.exe"
Name: "{autodesktop}\QC Bench"; Filename: "{app}\QC Bench.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\QC Bench.exe"; Description: "{cm:LaunchProgram,QC Bench}"; Flags: nowait postinstall skipifsilent
