; One file that installs, updates and removes the app for the current user.
; Built by package.ps1, which passes the version and the folder of the programs.
; It does the same as install.ps1 and uninstall.ps1.

; Another name and id make a copy for trying it out.
#ifndef App
  #define App "Windows Island"
  #define Id "6B0B7C52-6C0E-4E0B-9C55-0F3D7A3B8E21"
#endif

[Setup]
AppId={{{#Id}}
AppName={#App}
AppVersion={#Version}
AppVerName={#App} {#Version}
VersionInfoVersion={#Version}
DefaultDirName={localappdata}\Windows Island
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
; No administrator rights needed.
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
MinVersion=10.0.19041
ChangesEnvironment=yes
; The app is asked to close below, and opened again at the end.
CloseApplications=no
WizardStyle=modern dynamic
SetupIconFile=..\..\crates\skylight\assets\app.ico
UninstallDisplayIcon={app}\windows-island.exe
UninstallDisplayName={#App}
Compression=lzma2/max
SolidCompression=yes
OutputDir=..\..\target
OutputBaseFilename=WindowsIslandSetup

[Messages]
FinishedLabel=[name] is installed.%n%nIt asks before connecting to new AI tools. You can change your choice in settings under "AI tools".
FinishedLabelNoIcons=[name] is installed.%n%nIt asks before connecting to new AI tools. You can change your choice in settings under "AI tools".

[Tasks]
Name: startup; Description: "Open {#App} when I sign in"
Name: path; Description: "Add the ""wi"" command to terminals, to follow builds and tests on the island"

[Files]
Source: "{#Built}\windows-island.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Built}\windows-island-hook.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Built}\wi.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}\licenses"; DestName: "windows-island-license.txt"; Flags: ignoreversion
Source: "..\..\crates\skylight\assets\*-font-license.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "old-name.ps1"; Flags: dontcopy
Source: "path.ps1"; Flags: dontcopy

[Icons]
Name: "{userprograms}\{#App}"; Filename: "{app}\windows-island.exe"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Windows Island"; ValueData: """{app}\windows-island.exe"""; Tasks: startup; Flags: uninsdeletevalue

[Run]
Filename: "{app}\windows-island.exe"; Description: "Open {#App}"; Flags: nowait postinstall skipifsilent
; Silent updates open it again if it was open.
Filename: "{app}\windows-island.exe"; Flags: nowait; Check: WizardSilent and WasOpen

[UninstallRun]
; Takes our entries out of the AI tools' settings, and ends the voice chat sign-in.
Filename: "{app}\windows-island.exe"; Parameters: "--disconnect"; RunOnceId: "Disconnect"; Flags: runhidden

[Code]
const
  Running = 'WindowsIslandSingleInstance';
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  CloseMessage = $0010;

var
  Open, Done: Boolean;

function WasOpen: Boolean;
begin
  Result := Open;
end;

{ Asks the app to close, the same way Windows does at sign-out. }
function CloseApp: Boolean;
var
  Window: HWND;
  I: Integer;
begin
  Window := FindWindowByClassName('WindowsIslandInput');
  if Window = 0 then
    Window := FindWindowByClassName('SkylightInput');
  if Window <> 0 then
    PostMessage(Window, CloseMessage, 0, 0);
  for I := 1 to 50 do
  begin
    if not CheckForMutexes(Running) and not CheckForMutexes('SkylightSingleInstance') then
      Break;
    Sleep(100);
  end;
  Result := not CheckForMutexes(Running) and not CheckForMutexes('SkylightSingleInstance');
  { Its helper notices a moment later. }
  if Window <> 0 then
    Sleep(500);
end;

function Settings: String;
begin
  Result := ExpandConstant('{userappdata}\Windows Island\settings.txt');
  if not FileExists(Result) then
    Result := ExpandConstant('{userappdata}\Skylight\settings.txt');
  if not FileExists(Result) then
    Result := ExpandConstant('{userappdata}\Dynamic Islet\settings.txt');
end;

{ True when the user switched off opening at sign-in, in the app. }
function StaysOff: Boolean;
var
  Lines: TArrayOfString;
  I: Integer;
  Line: String;
begin
  Result := False;
  if not LoadStringsFromFile(Settings, Lines) then
    Exit;
  for I := 0 to GetArrayLength(Lines) - 1 do
  begin
    Line := Lowercase(Lines[I]);
    StringChangeEx(Line, ' ', '', True);
    if Line = 'start_with_windows=no' then
      Result := True;
  end;
end;

procedure InitializeWizard;
begin
  if StaysOff then
    WizardSelectTasks('!startup');
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Open := CheckForMutexes(Running) or CheckForMutexes('SkylightSingleInstance');
  if not CloseApp then
    Result := 'Windows Island is still open. Please quit it with a right-click on the island, then try again.';
end;

procedure Script(Name, Arguments: String);
var
  Code: Integer;
begin
  Exec('powershell.exe', '-NoProfile -ExecutionPolicy Bypass -File "' + ExpandConstant('{tmp}\') + Name + '" ' + Arguments,
    '', SW_HIDE, ewWaitUntilTerminated, Code);
end;

procedure SetPath(Add: Boolean);
var
  Old, New, Folder, Part, Rest: String;
  At: Integer;
  There: Boolean;
begin
  Folder := ExpandConstant('{app}');
  if not RegQueryStringValue(HKCU, 'Environment', 'Path', Old) then
    Old := '';
  { Other entries, and variables inside them, stay exactly as they are. }
  Rest := Old;
  New := '';
  There := False;
  while Rest <> '' do
  begin
    At := Pos(';', Rest);
    if At = 0 then
      At := Length(Rest) + 1;
    Part := Copy(Rest, 1, At - 1);
    Delete(Rest, 1, At);
    if CompareText(RemoveBackslash(Part), Folder) = 0 then
      There := True
    else
    begin
      if New <> '' then
        New := New + ';';
      New := New + Part;
    end;
  end;
  if Add and not There then
  begin
    if (Old <> '') and (Copy(Old, Length(Old), 1) <> ';') then
      Old := Old + ';';
    RegWriteExpandStringValue(HKCU, 'Environment', 'Path', Old + Folder);
  end
  else if There and not Add then
    RegWriteExpandStringValue(HKCU, 'Environment', 'Path', New);
end;

procedure CurStepChanged(Step: TSetupStep);
begin
  if Step = ssDone then
    Done := True;
  if Step <> ssPostInstall then
    Exit;
  { From when the app had another name. }
  if DirExists(ExpandConstant('{localappdata}\DynamicIslet')) then
  begin
    ExtractTemporaryFile('old-name.ps1');
    Script('old-name.ps1', '-Hook "' + ExpandConstant('{app}\windows-island-hook.exe') + '"');
  end;
  ExtractTemporaryFile('path.ps1');
  Script('path.ps1', '-Remove "' + ExpandConstant('{localappdata}\Skylight') + '"');
  SetPath(WizardIsTaskSelected('path'));
  RegDeleteValue(HKCU, RunKey, 'Skylight');
  DeleteFile(ExpandConstant('{userprograms}\Skylight.lnk'));
  DeleteFile(ExpandConstant('{localappdata}\Skylight\skylight.exe'));
  DeleteFile(ExpandConstant('{localappdata}\Skylight\skylight-hook.exe'));
  DeleteFile(ExpandConstant('{localappdata}\Skylight\sky.exe'));
  { Unticked during an update. }
  if not WizardIsTaskSelected('startup') then
    RegDeleteValue(HKCU, RunKey, 'Windows Island');
end;

{ An update that went wrong leaves the old version, which was open. }
procedure DeinitializeSetup;
var
  Code: Integer;
begin
  if Open and not Done and WizardSilent and not CheckForMutexes(Running) then
    Exec(ExpandConstant('{app}\windows-island.exe'), '', '', SW_SHOWNORMAL, ewNoWait, Code);
end;

function InitializeUninstall: Boolean;
begin
  Result := CloseApp;
  if not Result then
    MsgBox('Windows Island is still open. Please quit it with a right-click on the island, then try again.', mbError, MB_OK);
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
begin
  if Step = usPostUninstall then
  begin
    SetPath(False);
    { Also when the app itself switched it on. }
    RegDeleteValue(HKCU, RunKey, 'Windows Island');
  end;
end;
