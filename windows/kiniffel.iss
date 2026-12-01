; Inno Setup script for the Windows installer.
; The package-windows.sh script passes the version and icon path as defines.

#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif

#ifndef MyAppVersionNumeric
  #define MyAppVersionNumeric "1.0.0.0"
#endif

#ifndef IconFile
  #define IconFile "..\dist\kiniffel.ico"
#endif

#define MyAppName "KIniffel"
#define MyAppExeName "kiniffel.exe"

[Setup]
AppId={{8F0A6C1E-2B7D-4C9A-9E3F-5A1D7C4B2E60}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppName}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=KIniffel-Setup
SetupIconFile={#IconFile}
UninstallDisplayIcon={app}\kiniffel.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
#if Ver >= EncodeVer(6, 3, 0)
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#else
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
#endif
VersionInfoVersion={#MyAppVersionNumeric}
VersionInfoProductName={#MyAppName}
VersionInfoProductVersion={#MyAppVersionNumeric}
VersionInfoDescription=KIniffel fuer Windows
VersionInfoCompany={#MyAppName}

[Languages]
Name: "german"; MessagesFile: "compiler:Languages\German.isl"

[Tasks]
Name: "desktopicon"; Description: "Desktopverknuepfung erstellen"; GroupDescription: "Zusaetzliche Verknuepfungen:"; Flags: unchecked

[Files]
Source: "..\dist\kiniffel-windows-x86_64\kiniffel.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\kiniffel-windows-x86_64\kiniffel.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "LIESMICH.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\kiniffel.ico"; WorkingDir: "{app}"
Name: "{group}\{#MyAppName} deinstallieren"; Filename: "{uninstallexe}"; IconFilename: "{app}\kiniffel.ico"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\kiniffel.ico"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#MyAppName}}"; Flags: nowait postinstall skipifsilent
