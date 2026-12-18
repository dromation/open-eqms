; Inno Setup script for Open-EQMS. Built by packaging/package-windows.ps1, which passes
; AppVersion, StageDir, OutputDir and OutputName on the command line.
#ifndef AppVersion
  #define AppVersion "0.1.0-alpha"
#endif
#ifndef StageDir
  #error StageDir is required
#endif
#ifndef OutputDir
  #define OutputDir "."
#endif
#ifndef OutputName
  #define OutputName "Open-EQMS-setup"
#endif

[Setup]
AppId={{6C0C7D1E-5B1B-4C1E-9D3E-0E9E4D0A0E01}
AppName=Open-EQMS
AppVersion={#AppVersion}
AppPublisher=Dromation
AppPublisherURL=https://github.com/dromation/open-eqms
DefaultDirName={autopf}\Open-EQMS
DefaultGroupName=Open-EQMS
LicenseFile={#StageDir}\LICENSE
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName=Open-EQMS

[Dirs]
; The program saves its journal and settings in the working folder; never in Program Files.
Name: "{userdocs}\Open-EQMS"

[Files]
Source: "{#StageDir}\*"; DestDir: "{app}"; Flags: recursesubdirs createallsubdirs ignoreversion

[Icons]
Name: "{group}\Open-EQMS"; Filename: "{app}\open-eqms-desktop.exe"; WorkingDir: "{userdocs}\Open-EQMS"
Name: "{group}\Open-EQMS user guide"; Filename: "{app}\USER_GUIDE.md"
Name: "{autodesktop}\Open-EQMS"; Filename: "{app}\open-eqms-desktop.exe"; WorkingDir: "{userdocs}\Open-EQMS"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a desktop icon"; Flags: unchecked

[Run]
Filename: "{app}\open-eqms-desktop.exe"; WorkingDir: "{userdocs}\Open-EQMS"; Description: "Start Open-EQMS"; Flags: nowait postinstall skipifsilent
