; Windows installer of Fortibyte Studio (Inno Setup 6.7). It installs the launcher only: the person
; then picks the apps inside Fortibyte Studio, which downloads them into this same folder.
;
; Per user, without administrator rights: Fortibyte Studio writes the apps next to itself and never
; asks for elevation, so the folder must be writable by the account (crates/native/src/fortibyte_suite.rs).
; There is no fortibyte-studio portable.txt here: settings live in the usual per-user folders.
;
; ISCC /DSource=<folder with fortibyte-studio.exe and fortibyte-studio-licenses> /DVersion=0.21.1 fortibyte-studio.iss
#ifndef Source
  #error Pass /DSource=<folder of the built launcher>
#endif
#ifndef Version
  #error Pass /DVersion=<launcher version>
#endif
#ifndef OutDir
  #define OutDir "."
#endif

[Setup]
; Never change AppId: an update finds the installed copy by it.
AppId={{7B0C5E0B-6C1D-4C8E-9F57-1E6B3A2C9D41}
AppName=Fortibyte Studio
AppVersion={#Version}
AppVerName=Fortibyte Studio {#Version}
AppPublisher=Fortibyte
AppPublisherURL=https://fortibyte.it/suite
AppSupportURL=https://fortibyte.it/suite
VersionInfoVersion={#Version}
VersionInfoProductName=Fortibyte Studio
VersionInfoDescription=Fortibyte Studio Setup
DefaultDirName={localappdata}\Programs\Fortibyte Suite
DisableProgramGroupPage=yes
DisableWelcomePage=no
DisableDirPage=auto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir={#OutDir}
OutputBaseFilename=fortibyte-studio-{#Version}-windows-x64-setup
SetupIconFile=..\..\assets\app-icon\artcraft-launcher.ico
UninstallDisplayIcon={app}\fortibyte-studio.exe
UninstallDisplayName=Fortibyte Studio
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; Fortibyte Studio keeps running in the notification area when its window is closed and doesn't quit
; on a polite request, so an update has to end it.
CloseApplications=force
RestartApplications=no
; Only the launcher's own files are listed here; the apps are Fortibyte Studio's (see [Code]).

[Languages]
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
it.RunStudio=Apri Fortibyte Studio e scegli le app da installare
en.RunStudio=Open Fortibyte Studio and choose the apps to install
it.RemoveApps=Vuoi rimuovere anche le app Fortibyte installate da Fortibyte Studio?%n%nI documenti e le impostazioni restano.
en.RemoveApps=Also remove the Fortibyte apps installed by Fortibyte Studio?%n%nDocuments and settings stay.
it.NotAllRemoved=Alcune app sono ancora aperte e non sono state rimosse. Chiudile ed elimina la cartella:%n%n%1
it.StudioOpen=Fortibyte Studio è ancora aperto, forse vicino all'orologio. Chiudilo e riprova.
en.StudioOpen=Fortibyte Studio is still open, maybe next to the clock. Quit it and try again.
en.NotAllRemoved=Some apps are still open and were not removed. Close them and delete this folder:%n%n%1

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#Source}\fortibyte-studio.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Source}\fortibyte-studio-licenses\*"; DestDir: "{app}\fortibyte-studio-licenses"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\Fortibyte Studio"; Filename: "{app}\fortibyte-studio.exe"; WorkingDir: "{app}"
Name: "{autodesktop}\Fortibyte Studio"; Filename: "{app}\fortibyte-studio.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\fortibyte-studio.exe"; Description: "{cm:RunStudio}"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent

[Code]
{ A folder of the suite is an app only when it holds Fortibyte Studio's marker, .fortibyte-app:
  anything else the person put beside the launcher is left alone. }
function FindApp(Skip: TStringList; var Dir: String): Boolean;
var
  Rec: TFindRec;
begin
  Result := False;
  if FindFirst(ExpandConstant('{app}\*'), Rec) then
  try
    repeat
      if ((Rec.Attributes and FILE_ATTRIBUTE_DIRECTORY) <> 0)
        and ((Rec.Attributes and FILE_ATTRIBUTE_REPARSE_POINT) = 0)
        and (Rec.Name <> '.') and (Rec.Name <> '..')
        and FileExists(ExpandConstant('{app}\') + Rec.Name + '\.fortibyte-app')
        and (Skip.IndexOf(Rec.Name) < 0) then
      begin
        Dir := Rec.Name;
        Result := True;
        Exit;
      end;
    until not FindNext(Rec);
  finally
    FindClose(Rec);
  end;
end;

{ Takes away what crates/native/src/default_app.rs wrote for the app: its file types. }
procedure ForgetDefaults(Id: String);
var
  Capabilities, Name: String;
  Types: TArrayOfString;
  I: Integer;
begin
  Capabilities := 'Software\Fortibyte\Apps\' + Id + '\Capabilities';
  if RegGetValueNames(HKCU, Capabilities + '\FileAssociations', Types) then
    for I := 0 to GetArrayLength(Types) - 1 do
      RegDeleteValue(HKCU, 'Software\Classes\' + Types[I] + '\OpenWithProgids', 'Fortibyte.' + Id);
  if RegQueryStringValue(HKCU, Capabilities, 'ApplicationName', Name) then
    RegDeleteValue(HKCU, 'Software\RegisteredApplications', Name);
  RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\Fortibyte.' + Id);
  RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Fortibyte\Apps\' + Id);
  RegDeleteKeyIfEmpty(HKCU, 'Software\Fortibyte\Apps');
  RegDeleteKeyIfEmpty(HKCU, 'Software\Fortibyte');
end;

procedure RemoveApps;
var
  Kept: TStringList;
  Dir, Path: String;
begin
  Kept := TStringList.Create;
  try
    if not FindApp(Kept, Dir) then Exit;
    if SuppressibleMsgBox(CustomMessage('RemoveApps'), mbConfirmation, MB_YESNO, IDNO) <> IDYES then Exit;
    while FindApp(Kept, Dir) do
    begin
      Path := ExpandConstant('{app}\') + Dir;
      { The program first: a running app keeps its file, and then its folder stays whole. }
      if (not FileExists(Path + '\' + Dir + '.exe') or DeleteFile(Path + '\' + Dir + '.exe')) and DelTree(Path, True, True, True) then
      begin
        ForgetDefaults(Dir);
        Continue;
      end;
      Kept.Add(Dir);
    end;
    if Kept.Count > 0 then
      SuppressibleMsgBox(FmtMessage(CustomMessage('NotAllRemoved'), [ExpandConstant('{app}')]), mbInformation, MB_OK, IDOK);
  finally
    Kept.Free;
  end;
end;

{ A running program can't be opened for writing. }
function StudioOpen: Boolean;
var
  Path: String;
  Stream: TFileStream;
begin
  Result := False;
  Path := ExpandConstant('{app}\fortibyte-studio.exe');
  if FileExists(Path) then
  try
    Stream := TFileStream.Create(Path, fmOpenReadWrite);
    Stream.Free;
  except
    Result := True;
  end;
end;

function InitializeUninstall: Boolean;
var
  Attempt: Integer;
begin
  { An antivirus reading the program keeps it busy too, for a moment. }
  for Attempt := 1 to 6 do
  begin
    Result := not StudioOpen;
    if Result then Exit;
    Sleep(500);
  end;
  while not Result do
  begin
    if SuppressibleMsgBox(CustomMessage('StudioOpen'), mbError, MB_RETRYCANCEL, IDCANCEL) <> IDRETRY then Exit;
    Result := not StudioOpen;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    RemoveApps;
    RemoveDir(ExpandConstant('{app}'));
  end;
end;
