#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

[Setup]
AppId={{8F3C2B4E-5A1D-4C7E-9B62-3D0A1E7F4A55}
AppName=Authenticator
CloseApplications=yes
SetupIconFile=..\..\assets\icon.ico
UninstallDisplayIcon={app}\Authenticator.exe
AppVersion={#AppVersion}
DefaultDirName={autopf}\Authenticator
DefaultGroupName=Authenticator
OutputDir=..\..\dist
OutputBaseFilename=Authenticator-Setup-{#AppVersion}
Compression=lzma2
SolidCompression=yes
PrivilegesRequired=lowest
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayName=Authenticator

[Tasks]
Name: "desktopicon"; Description: "Tạo biểu tượng ngoài Desktop"; Flags: unchecked

[Files]
Source: "..\..\target\release\authenticator-rust.exe"; DestDir: "{app}"; DestName: "Authenticator.exe"; Flags: ignoreversion

[Icons]
Name: "{group}\Authenticator"; Filename: "{app}\Authenticator.exe"
Name: "{autodesktop}\Authenticator"; Filename: "{app}\Authenticator.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\Authenticator.exe"; Description: "Mở Authenticator"; Flags: nowait postinstall skipifsilent

; Lưu ý: trình gỡ cài đặt KHÔNG xóa %APPDATA%\Authenticator (kho mã hóa của người dùng).
