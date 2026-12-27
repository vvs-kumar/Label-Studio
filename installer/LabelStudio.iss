; Label Studio — VVS Innovations Windows Setup Wizard (Inno Setup 6)
; Auto-detects 32-bit (x86) vs 64-bit (x64) Windows.
; Installs per-user WITHOUT Admin privileges by default (optional All-Users dialog).

#define AppName "Label Studio"
#define AppPublisher "VVS Innovations"
#define AppVersion "0.3.1"
#define AppExeName "LabelStudio.exe"

[Setup]
AppId={{8F6E3D9A-4B2C-4F1E-9A7B-3C5D8E2F1A04}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
DefaultDirName={autopf}\{#AppPublisher}\{#AppName}
DefaultGroupName={#AppPublisher}\{#AppName}
OutputDir=..\dist\setup
OutputBaseFilename=LabelStudio_Setup_v{#AppVersion}_x86_x64
SetupIconFile=..\assets\label_studio.ico
WizardImageFile=..\assets\wizard_banner.bmp
WizardSmallImageFile=..\assets\wizard_small.bmp
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes

; NO ADMIN REQUIRED BY DEFAULT — user can optionally choose All Users (Admin) if desired.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog

; Support both 32-bit (x86) and 64-bit (x64) Windows automatically!
ArchitecturesAllowed=x86 x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

UninstallDisplayIcon={app}\{#AppExeName}
UninstallDisplayName={#AppName} ({#AppPublisher})
ChangesAssociations=yes
DisableProgramGroupPage=auto
LicenseFile=..\LICENSE

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &Desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: checkedonce
Name: "assoc"; Description: "Associate .otd label documents with {#AppName}"; GroupDescription: "File associations:"; Flags: checkedonce

[Files]
; Auto-select 64-bit binary on 64-bit Windows, 32-bit binary on 32-bit Windows
Source: "..\dist\bin\x64\LabelStudio.exe"; DestDir: "{app}"; DestName: "{#AppExeName}"; Check: Is64BitInstallMode; Flags: ignoreversion
#ifexist "..\dist\bin\x86\LabelStudio.exe"
Source: "..\dist\bin\x86\LabelStudio.exe"; DestDir: "{app}"; DestName: "{#AppExeName}"; Check: not Is64BitInstallMode; Flags: ignoreversion
#endif

; Assets, license, docs, and sample Excel/CSV datasets
Source: "..\assets\label_studio.ico"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "..\sample_data\*"; DestDir: "{app}\sample_data"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\docs\Setup_Guide.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppPublisher}\{#AppName}"; Filename: "{app}\{#AppExeName}"; IconFilename: "{app}\assets\label_studio.ico"
Name: "{autoprograms}\{#AppPublisher}\Sample Data"; Filename: "{app}\sample_data"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; IconFilename: "{app}\assets\label_studio.ico"; Tasks: desktopicon

[Registry]
; Per-user or per-machine .otd file association (uses HKA so NO admin required in per-user mode!)
Root: HKA; Subkey: "Software\Classes\.otd"; ValueType: string; ValueName: ""; ValueData: "VVS.LabelStudio.Document"; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\VVS.LabelStudio.Document"; ValueType: string; ValueName: ""; ValueData: "Label Studio Document"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\VVS.LabelStudio.Document\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\assets\label_studio.ico,0"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\VVS.LabelStudio.Document\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExeName}"" ""%1"""; Tasks: assoc

[Run]
Filename: "{app}\{#AppExeName}"; Description: "Launch {#AppName}"; Flags: nowait postinstall skipifsilent

[Code]
procedure CurPageChanged(CurPageID: Integer);
begin
  if CurPageID = wpReady then
  begin
    if Is64BitInstallMode then
      WizardForm.ReadyLabel.Caption := 'Setup is ready to install Label Studio (64-bit Windows build detected).'
    else
      WizardForm.ReadyLabel.Caption := 'Setup is ready to install Label Studio (32-bit Windows build detected).';
  end;
end;
