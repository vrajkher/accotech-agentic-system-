[Setup]
AppName=AccoTech Local
AppVersion=0.1.0
DefaultDirName={localappdata}\Programs\AccoTech
PrivilegesRequired=lowest
OutputDir=..\target\installer
OutputBaseFilename=AccoTech-Local
ArchitecturesAllowed=x64compatible
DisableProgramGroupPage=yes
[Files]
Source: "..\target\doc-bin\accotech-documents\*"; DestDir: "{app}\worker"; Flags: recursesubdirs createallsubdirs
Source: "..\target\release\accotech.exe"; DestDir: "{app}"
Source: "..\apps\dashboard\dist\*"; DestDir: "{app}\dashboard"
Source: "start.cmd"; DestDir: "{app}"
[Icons]
Name: "{userprograms}\AccoTech Local"; Filename: "{app}\start.cmd"; WorkingDir: "{app}"
