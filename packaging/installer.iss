; VerseKit - installer for Windows (Inno Setup 6).
; Copyright (C) 2026 Xharig
; SPDX-License-Identifier: GPL-3.0-only
;
; Build:  ISCC /DAppVersion=<version> packaging\installer.iss
; Input:  target\release\versekit.exe with its versekit.pdb, and dist\erweiterung\ (packaging\hangar-exporter.ps1
;         fills it).
; Output: dist\VerseKit-Setup.exe
;
; The installer puts the program into the user's own program folder (no administrator, also not for the
; silent update) and never touches the player's data when installing. Uninstalling by hand asks whether the
; player's data go too (default: no); the program removes them itself (`data_removal::SWITCH`), only its own
; files. A silent uninstall never removes them. Before they go the player is asked whether to make a backup
; first (default: yes, `data_removal::BACKUP_SWITCH`); if it was wanted and fails, nothing is removed.
;
; The values below are defaults; a check of the installer on a working computer gives each of them its own
; value (/DTestRun=1 and the others), so that it never meets the real installation, its start menu entries,
; its start with Windows or its running program.

#ifndef AppName
  #define AppName "VerseKit"
#endif
#define AppPublisher "Xharig"
#define AppURL "https://github.com/Xharig/VerseKit"
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
; The identity of the installation. It never changes: the update of every earlier version finds its
; installation by it (one entry in "Apps & Features", one folder).
#ifndef AppIdGuid
  #define AppIdGuid "7C4B1E93-2A6F-4D58-B0E1-9F3A5C8D2461"
#endif
; The program file in the installation folder.
#ifndef ProgramFile
  #define ProgramFile "VerseKit.exe"
#endif
; The program file of an earlier installation (5.0 to 5.2 kept the name of 4.12). It is ended before the files
; are copied and removed once the new one is in place; the update helper of those versions starts the file
; the installer names under ProgramKey, which is the new one.
; old-names: begin
#ifndef OldProgramFile
  #define OldProgramFile "SC-BP-Watcher.exe"
#endif
; old-names: end
; The value under the user's Run key; the program writes the same name (`autostart::NAME`).
#ifndef RunValue
  #define RunValue "VerseKit"
#endif
; Where the installer names its program file for the update helper of 5.2.2 and earlier, which starts that file.
#ifndef ProgramKey
  #define ProgramKey "Software\Xharig\VerseKit"
#endif
#ifndef SourceExe
  #define SourceExe "..\target\release\versekit.exe"
#endif
; The small symbol file of exactly that build: the function names only (about 12 MB, packed about 3 MB), written
; beside the full one by the release build (crates/versekit-app/build.rs, the linker's /PDBSTRIPPED). It lies beside
; the program file under the name the program file asks for, so that the hang guard (`hang_guard`) names the
; functions in the error log. The full file with the lines (about 120 MB) is not in the setup: it goes to the archive
; of the releases (tools/symbole_holen.ps1) and resolves the places of a report later (tools/haenger_zeilen.ps1).
; Only the file of the same build fits (its GUID): every setup carries its own, and every update replaces it.
#ifndef SourcePdb
  #define SourcePdb "..\target\release\versekit-public.pdb"
#endif
; The open-source libraries of the program files with their licence texts (cargo run --release -p versekit-licences --
; target\licences writes it).
#ifndef LicenceList
  #define LicenceList "..\target\licences\LIZENZEN-Bibliotheken.txt"
#endif
#ifndef ExtensionDir
  #define ExtensionDir "..\dist\erweiterung"
#endif
; The Stream Deck plugin (tools\streamdeck_paket.ps1 writes it); the page "Keys & Stream Deck" opens it from {app}.
#ifndef StreamDeckPlugin
  #define StreamDeckPlugin "..\target\streamdeck\VerseKit.streamDeckPlugin"
#endif
; The Touch Portal plugin (tools\touchportal_paket.ps1 writes it).
#ifndef TouchPortalPlugin
  #define TouchPortalPlugin "..\target\touchportal\VerseKit.tpp"
#endif
#ifndef TouchPortalPages
  #define TouchPortalPages "..\target\touchportal\VerseKit-Seiten-*.tpz2"
#endif
#ifndef TouchPortalIcons
  #define TouchPortalIcons "..\target\touchportal\VerseKit-Icons.tpi"
#endif
#ifndef OutputName
  #define OutputName "VerseKit-Setup"
#endif

; Windows wants plain numbers for the file version: "5.0.0-rc1" becomes "5.0.0".
#define NumberVersion AppVersion
#if Pos("-", NumberVersion) > 0
  #define NumberVersion Copy(NumberVersion, 1, Pos("-", NumberVersion) - 1)
#endif

[Setup]
AppId={{{#AppIdGuid}}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}/issues
AppUpdatesURL={#AppURL}/releases
VersionInfoVersion={#NumberVersion}
VersionInfoProductName={#AppName}
VersionInfoCopyright=Copyright (C) 2026 Xharig. GPL-3.0-only
MinVersion=10.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

; The running program is closed before its file is replaced; `force` ends it also when it does not answer.
; No AppMutex: it only asks the user to close the program and stops the silent update.
CloseApplications=force
; The Restart Manager starts nothing again: after an update the program started (/VKUPDATE) DeinitializeSetup
; starts it, after the silent update of the helper of 5.2.2 and earlier that helper, and [Run] after an
; installation by hand. Two ways would start it twice.
RestartApplications=no

; The user's own program folder, no administrator. An existing installation keeps its folder; the default is
; only for a new one.
PrivilegesRequired=lowest
UsePreviousAppDir=yes
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
; The start menu folder carries the current name, also over an installation with an earlier name.
UsePreviousGroup=no
DisableProgramGroupPage=yes
DisableDirPage=auto

OutputDir=..\dist
; Every update looks for a file ending in "-setup.exe": the name stays.
OutputBaseFilename={#OutputName}
SetupIconFile=..\icon.ico
UninstallDisplayIcon={app}\{#ProgramFile}
UninstallDisplayName={#AppName}
; The entry in "Apps & Features" only where Setup may write it: an antivirus or a lock on exactly that key otherwise
; stops the whole installation (access denied). Without it the uninstaller in the folder still works.
CreateUninstallRegKey=UninstallEntryPossible
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "deutsch"; MessagesFile: "compiler:Languages\German.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

; What the program does, its limits, its data and where to get help, before anything is installed (welcome page).
[Messages]
deutsch.WelcomeLabel2=Dieser Assistent installiert [name/ver].%n%nVerseKit ist ein inoffizieller, unabhängiger Begleiter für Star Citizen. Es liest die Dateien und Protokolle des Spiels auf diesem PC (Game.log, Spieldaten, Telemetrie) und zeigt daraus Baupläne, Lager und Werte. Es greift nicht in den Spielprozess ein. Eine Taste geht nur ans Spiel, wenn du selbst eine Taste am Stream Deck oder in Touch Portal drückst. Die Telemetrie des Spiels bleibt auf diesem PC. Was VerseKit sonst abruft oder sendet, steht in PRIVACY.md im Repository.%n%nHilfe und Fragen zum Datenschutz: Discord (xharig.com/discord) oder die GitHub-Issues (github.com/Xharig/VerseKit/issues).
english.WelcomeLabel2=This wizard installs [name/ver].%n%nVerseKit is an unofficial, independent companion for Star Citizen. It reads the files and logs of the game on this PC (Game.log, game data, telemetry) and shows blueprints, stock and values from them. It does not interfere with the game process. A key only goes to the game when you press a key on the Stream Deck or in Touch Portal yourself. The telemetry of the game stays on this PC. What else VerseKit fetches or sends is in PRIVACY.md in the repository.%n%nHelp and privacy questions: Discord (xharig.com/discord) or the GitHub issues (github.com/Xharig/VerseKit/issues).

[CustomMessages]
deutsch.AutostartTask=Mit Windows starten
deutsch.AfterInstallGroup=Nach der Installation:
english.AutostartTask=Start with Windows
english.AfterInstallGroup=After installation:
deutsch.StillRunning=VerseKit läuft noch und lässt sich nicht beenden – wahrscheinlich wurde es als Administrator gestartet.%n%nBitte beende VerseKit selbst: Rechtsklick auf das VerseKit-Symbol im Infobereich neben der Uhr, dann „Beenden“ (oder im Task-Manager). Klicke danach auf „Wiederholen“.
english.StillRunning=VerseKit is still running and cannot be closed – it was probably started as administrator.%n%nPlease close VerseKit yourself: right-click the VerseKit icon in the notification area next to the clock, then "Quit" (or use Task Manager). Then click "Retry".
deutsch.StillRunningSilent=VerseKit läuft noch und lässt sich nicht beenden.
english.StillRunningSilent=VerseKit is still running and cannot be closed.
deutsch.CannotCheck=Es lässt sich nicht prüfen, ob VerseKit noch läuft.%n%nBitte beende VerseKit selbst, falls es läuft: Rechtsklick auf das VerseKit-Symbol im Infobereich neben der Uhr, dann „Beenden“. Klicke danach auf „Wiederholen“.
english.CannotCheck=It cannot be checked whether VerseKit is still running.%n%nPlease close VerseKit yourself if it runs: right-click the VerseKit icon in the notification area next to the clock, then "Quit". Then click "Retry".
deutsch.NetworkStays=Dein Datenordner auf dem Netzlaufwerk wird nicht angefasst und bleibt liegen:%n%n%1
english.NetworkStays=Your data folder on the network drive is not touched and stays:%n%n%1
deutsch.DeleteDataQuestion=Sollen auch deine VerseKit-Daten gelöscht werden?%n%nDazu gehören deine Baupläne, dein Lager, deine Einstellungen und alles andere, was VerseKit gespeichert hat. Gelöscht werden VerseKits Ordner und Dateien mit VerseKits Dateinamen an diesen Orten:%n%n%1%nAndere Dateien bleiben.%n%n%2Auch VerseKits eigene Sicherungen (die automatischen, vom ersten Start, vor Updates und vor einem Versionswechsel) werden gelöscht. Das lässt sich nicht rückgängig machen. Wähle „Nein“, wenn du VerseKit später wieder installieren und deine Daten behalten willst.
english.DeleteDataQuestion=Also delete your VerseKit data?%n%nThis includes your blueprints, your inventory, your settings and everything else VerseKit has saved. VerseKit's folders and the files with VerseKit's file names are deleted, at these places:%n%n%1%nOther files stay.%n%n%2VerseKit's own backups (the automatic ones, from the first start, before updates and before a change of version) are deleted too. This cannot be undone. Choose "No" if you want to install VerseKit again later and keep your data.
deutsch.DeletingData=VerseKit-Daten werden gelöscht …
english.DeletingData=Deleting VerseKit data …
deutsch.MissingIntro=VerseKit ist installiert. An einer Stelle hat Windows Setup aber den Zugriff verweigert (oft ist das ein Virenschutz):
english.MissingIntro=VerseKit is installed. At one place, though, Windows denied Setup access (often an antivirus):
deutsch.MissingShortcuts=• Die Verknüpfungen im Startmenü fehlen. Starte VerseKit über diese Datei (Rechtsklick › „An Start anheften“ legt eine Verknüpfung an):%n    %1
english.MissingShortcuts=• The shortcuts in the Start menu are missing. Start VerseKit with this file (right-click › "Pin to Start" makes a shortcut):%n    %1
deutsch.MissingDesktop=• Die Verknüpfung auf dem Desktop fehlt. Rechtsklick auf diese Datei › „Senden an“ › „Desktop (Verknüpfung erstellen)“:%n    %1
english.MissingDesktop=• The desktop shortcut is missing. Right-click this file › "Send to" › "Desktop (create shortcut)":%n    %1
deutsch.MissingUninstall=• Der Eintrag unter „Apps & Features“ fehlt. Deinstallieren kannst du VerseKit trotzdem mit dieser Datei:%n    %1
english.MissingUninstall=• The entry in "Apps & Features" is missing. You can still uninstall VerseKit with this file:%n    %1
deutsch.MissingFix=Nachholen: VerseKit im Virenschutz als Ausnahme eintragen und Setup noch einmal starten. Deine Daten bleiben dabei, wie sie sind.
english.MissingFix=To catch up: add VerseKit as an exception in your antivirus and run Setup once more. Your data stay as they are.
deutsch.BackupQuestion=Soll vorher eine Sicherung deiner VerseKit-Daten angelegt werden?%n%nSie liegt als Datei neben dem Datenordner und bleibt erhalten, auch wenn die Daten gelöscht werden. Mit ihr lässt sich später alles wieder einspielen.
english.BackupQuestion=Make a backup of your VerseKit data first?%n%nIt is a file next to the data folder and stays even when the data are deleted. With it everything can be put back later.
deutsch.BackingUp=Sicherung wird angelegt …
english.BackingUp=Making the backup…
deutsch.BackupMade=Deine Sicherung liegt hier:%n%n%1%n%nSie bleibt liegen, auch wenn VerseKit und die Daten gelöscht werden.
english.BackupMade=Your backup is here:%n%n%1%n%nIt stays, also when VerseKit and the data are deleted.
deutsch.BackupsMade=Deine Sicherungen liegen hier, eine Datei für jeden Datenordner:%n%n%1%n%nSie bleiben liegen, auch wenn VerseKit und die Daten gelöscht werden.
english.BackupsMade=Your backups are here, one file for each data folder:%n%n%1%n%nThey stay, also when VerseKit and the data are deleted.
deutsch.BackupFailed=Die Sicherung konnte nicht angelegt werden. Deine Daten wurden deshalb nicht gelöscht und liegen noch an ihrem Platz. Du kannst die Sicherung in VerseKit selbst anlegen und danach noch einmal deinstallieren.
english.BackupFailed=The backup could not be made. Your data were therefore not deleted and are still where they were. You can make the backup in VerseKit itself and uninstall again afterwards.
deutsch.DeleteDataFailed=Ein Teil deiner VerseKit-Daten konnte nicht gelöscht werden (vielleicht ist eine Datei noch geöffnet). Er liegt noch an den genannten Orten und kann von Hand gelöscht werden.
english.DeleteDataFailed=Part of your VerseKit data could not be deleted (perhaps a file is still open). It is still at the places shown and can be deleted by hand.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "autostart"; Description: "{cm:AutostartTask}"; GroupDescription: "{cm:AfterInstallGroup}"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "{#ProgramFile}"; Flags: ignoreversion
; A real setup cannot be built without the symbol file of its build; a check setup (another small program) may lack it.
#ifdef TestRun
Source: "{#SourcePdb}"; DestDir: "{app}"; DestName: "versekit.pdb"; Flags: ignoreversion skipifsourcedoesntexist
#else
Source: "{#SourcePdb}"; DestDir: "{app}"; DestName: "versekit.pdb"; Flags: ignoreversion
#endif
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
; A real setup cannot be built without the licence texts; a check setup may lack them.
#ifdef TestRun
Source: "{#LicenceList}"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
#else
Source: "{#LicenceList}"; DestDir: "{app}"; Flags: ignoreversion
#endif
; The Hangar-Exporter for Firefox (signed by Mozilla) with its licence and the address of its source. The
; installer only puts the file there; it installs nothing into a browser.
Source: "{#ExtensionDir}\*"; DestDir: "{app}\erweiterung"; Flags: ignoreversion
; The Stream Deck plugin with its profiles. A real setup cannot be built without it; a check setup may lack it.
#ifdef TestRun
Source: "{#StreamDeckPlugin}"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
#else
Source: "{#StreamDeckPlugin}"; DestDir: "{app}"; Flags: ignoreversion
#endif
; The Touch Portal plugin, put into Touch Portal by VerseKit or imported by hand from {app}; as above, a check setup may lack it.
#ifdef TestRun
Source: "{#TouchPortalPlugin}"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#TouchPortalIcons}"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#TouchPortalPages}"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
#else
Source: "{#TouchPortalPlugin}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#TouchPortalIcons}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#TouchPortalPages}"; DestDir: "{app}"; Flags: ignoreversion
#endif

; Removed before the new files come: an older Hangar-Exporter, and the shortcuts of the earlier product names.
; Only the exact names an earlier installer made, never a pattern: a shortcut the user made with the product
; name in it stays. A desktop shortcut goes only together with its replacement (task "desktopicon").
[InstallDelete]
Type: files; Name: "{app}\erweiterung\*.xpi"
; old-names: begin
#ifndef TestRun
Type: files; Name: "{autoprograms}\SC BP Watcher\SC BP Watcher.lnk"
Type: files; Name: "{autoprograms}\SC BP Watcher\{cm:UninstallProgram,SC BP Watcher}.lnk"
Type: files; Name: "{autoprograms}\VerseKit\SC BP Watcher.lnk"
Type: files; Name: "{autoprograms}\VerseKit\{cm:UninstallProgram,SC BP Watcher}.lnk"
Type: files; Name: "{autoprograms}\Verse-Kit\Verse-Kit.lnk"
Type: files; Name: "{autoprograms}\Verse-Kit\{cm:UninstallProgram,Verse-Kit}.lnk"
Type: dirifempty; Name: "{autoprograms}\SC BP Watcher"
Type: dirifempty; Name: "{autoprograms}\Verse-Kit"
Type: files; Name: "{autodesktop}\SC BP Watcher.lnk"; Tasks: desktopicon
Type: files; Name: "{autodesktop}\Verse-Kit.lnk"; Tasks: desktopicon
#endif
; old-names: end

; The program file of the earlier name, should it have stayed (in use while installing).
[UninstallDelete]
; old-names: begin
Type: files; Name: "{app}\{#OldProgramFile}"
; old-names: end

; Only where Setup may write: a shortcut it may not save (access denied) otherwise brings an error box of its own
; for each shortcut. What is left out is named once at the end ([Code] ReportMissing).
[Icons]
Name: "{code:ShortcutFolder}\{#AppName}"; Filename: "{app}\{#ProgramFile}"; Check: ShortcutsPossible
Name: "{code:ShortcutFolder}\{cm:UninstallProgram,{#AppName}}"; Filename: "{uninstallexe}"; Check: ShortcutsPossible
Name: "{code:DesktopFolder}\{#AppName}"; Filename: "{app}\{#ProgramFile}"; Tasks: desktopicon; Check: DesktopPossible

[Registry]
; The start with Windows, when it was chosen, on a new installation only: over an existing one the program
; takes over the entry of an earlier name itself and keeps it switched off when the user switched it off.
; The switch tells the program that the system started it (`autostart::SYSTEM_START`): only a start by hand opens
; the main window by itself.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "{#RunValue}"; \
  ValueData: """{app}\{#ProgramFile}"" ""--systemstart"""; Flags: uninsdeletevalue; Tasks: autostart; Check: IsNewInstallation
Root: HKCU; Subkey: "{#ProgramKey}"; ValueType: string; ValueName: "Programm"; ValueData: "{app}\{#ProgramFile}"; \
  Flags: uninsdeletekey

[Run]
; Only after an installation by hand: after an update DeinitializeSetup or the helper of 5.2.2 and earlier starts
; the program.
Filename: "{app}\{#ProgramFile}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent; Check: not IsUpdateRun

[Code]
{ An update the program started itself (`update_run::setup_arguments`) comes with these switches:
    /VKUPDATE                 the run is an update of the program
    /VKPIDS=1,2               the processes of the program to wait for before installing
    /VKSPERRE="..."           the lock, removed before the program is started again
    /VKERGEBNIS="..."         where the exit code goes
    /VKPROTOKOLL="..."        the update log the lines go to
    /VKKEINSTART              the player ended the program: it is not started again afterwards
  Without /VKUPDATE (by hand, or the helper of 5.2.2 and earlier) none of this happens.
  The program steps down only once this process has written LIFE_SIGN into the update log
  (`update_run::LIFE_SIGN`); both sides change together. }

const
  RUN_KEY = 'Software\Microsoft\Windows\CurrentVersion\Run';
  SYNCHRONIZE = $00100000;
  WAIT_OBJECT_0 = 0;
  { How long the update waits for the program to end by itself, in milliseconds. }
  WAIT_MILLISECONDS = 60000;
  LOCK_NAME = 'update-sperre.json';
  RESULT_NAME = 'update-ergebnis.txt';
  LOG_NAME = 'update-helfer.txt';
  LIFE_SIGN = 'Installer started';
  { The exit code written when the program did not end by itself (as the helper of 5.2.2 and earlier). }
  CODE_OLD_STUCK = 91;
  { How long a program ended by force may take to leave the process list, and how often it is asked, in
    milliseconds. }
  PROCESS_WAIT = 5000;
  PROCESS_POLL = 200;
  { What the process list says of the program. }
  PROGRAM_GONE = 0;
  PROGRAM_RUNS = 1;
  PROGRAM_UNKNOWN = 2;

var
  WasInstalled: Boolean;
  { How far Setup came, for the exit code the update writes. }
  Prepared: Boolean;
  Installing: Boolean;
  Installed: Boolean;
  Stuck: Boolean;
  { The program was ended and checked at the start of the uninstall. }
  UninstallStarted: Boolean;
  { Whether Setup may write the shortcuts and the entry in "Apps & Features"; each asked once (Checked). }
  ShortcutsChecked, ShortcutsOk: Boolean;
  DesktopChecked, DesktopOk: Boolean;
  UninstallChecked, UninstallOk: Boolean;
  { A silent update over an installation without a desktop shortcut makes none (set at the start of the copy). }
  DesktopLeftAway: Boolean;

function OpenProcess(DesiredAccess: DWORD; InheritHandle: BOOL; ProcessId: DWORD): THandle;
  external 'OpenProcess@kernel32.dll stdcall'; { privacy-ok: a function of a Windows library, no address }
function WaitForSingleObject(Handle: THandle; Milliseconds: DWORD): DWORD;
  external 'WaitForSingleObject@kernel32.dll stdcall'; { privacy-ok: a function of a Windows library, no address }
function CloseHandle(Handle: THandle): BOOL;
  external 'CloseHandle@kernel32.dll stdcall'; { privacy-ok: a function of a Windows library, no address }
function GetTickCount(): DWORD;
  external 'GetTickCount@kernel32.dll stdcall'; { privacy-ok: a function of a Windows library, no address }
function GetCurrentProcessId(): DWORD;
  external 'GetCurrentProcessId@kernel32.dll stdcall'; { privacy-ok: a function of a Windows library, no address }
function ProcessIdToSessionId(ProcessId: DWORD; var SessionId: DWORD): BOOL;
  external 'ProcessIdToSessionId@kernel32.dll stdcall'; { privacy-ok: a function of a Windows library, no address }

function IsNewInstallation(): Boolean;
begin
  Result := not WasInstalled;
end;

{ The folder of the start menu shortcuts. A check setup puts them into the folder of /VKVERKNUEPFUNGEN instead, so
  that it never writes into the real start menu. }
function ShortcutFolder(Param: String): String;
begin
  Result := ExpandConstant('{group}');
#ifdef TestRun
  if ExpandConstant('{param:VKVERKNUEPFUNGEN|}') <> '' then
    Result := ExpandConstant('{param:VKVERKNUEPFUNGEN|}');
#endif
end;

{ The folder of the desktop shortcut; a check setup takes the folder of /VKVERKNUEPFUNGEN as for the start menu. }
function DesktopFolder(Param: String): String;
begin
  Result := ExpandConstant('{autodesktop}');
#ifdef TestRun
  if ExpandConstant('{param:VKVERKNUEPFUNGEN|}') <> '' then
    Result := ExpandConstant('{param:VKVERKNUEPFUNGEN|}');
  if ExpandConstant('{param:VKDESKTOP|}') <> '' then
    Result := ExpandConstant('{param:VKDESKTOP|}');
#endif
end;

{ Are the tasks named on the command line (/TASKS= or /MERGETASKS=)? Then they hold as given. }
function TasksGiven(): Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount() do
    if (Pos('/TASKS=', Uppercase(ParamStr(I))) = 1) or (Pos('/MERGETASKS=', Uppercase(ParamStr(I))) = 1) then
      Result := True;
end;

{ Is a desktop shortcut of the program there, under its name or a name an earlier installer gave it? }
function DesktopShortcutThere(): Boolean;
var
  Dir: String;
begin
  Dir := AddBackslash(DesktopFolder(''));
  Result := FileExists(Dir + '{#AppName}.lnk');
  // old-names: begin
  Result := Result or FileExists(Dir + 'Verse-Kit.lnk') or FileExists(Dir + 'SC BP Watcher.lnk');
  // old-names: end
end;

{ May Setup save a file in `Dir`? Saves an empty file there and removes it; a folder made for the test only goes
  again (when empty). }
function FolderWritable(const Dir: String): Boolean;
var
  Existed: Boolean;
  Probe: String;
begin
  Existed := DirExists(Dir);
  Result := ForceDirectories(Dir);
  if Result then
  begin
    Probe := AddBackslash(Dir) + 'versekit-schreibprobe.lnk';
    Result := SaveStringToFile(Probe, '', False);
    if Result then
      DeleteFile(Probe);
  end;
  if not Existed then
    RemoveDir(Dir);
  if not Result then
    Log('No write access, left out: ' + Dir);
end;

function ShortcutsPossible(): Boolean;
begin
  if not ShortcutsChecked then
  begin
    ShortcutsOk := FolderWritable(ShortcutFolder(''));
    ShortcutsChecked := True;
  end;
  Result := ShortcutsOk;
end;

function DesktopPossible(): Boolean;
begin
  Result := False;
  if DesktopLeftAway then
    Exit;
  if not DesktopChecked then
  begin
    DesktopOk := FolderWritable(DesktopFolder(''));
    DesktopChecked := True;
  end;
  Result := DesktopOk;
end;

{ May Setup write the entry in "Apps & Features"? Writes a value into its key and removes it again (the key itself
  Setup writes right after). }
function UninstallEntryPossible(): Boolean;
var
  Key: String;
begin
  if not UninstallChecked then
  begin
    Key := 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{' + '{#AppIdGuid}' + '}_is1';
#ifdef TestRun
    { A check setup with /VKEINTRAGGESPERRT=1 tries a key Windows refuses (a name longer than 255 signs), so the
      write fails for real without changing any rights. }
    if ExpandConstant('{param:VKEINTRAGGESPERRT|}') = '1' then
      Key := 'Software\Xharig\' + StringOfChar('x', 300);
#endif
    UninstallOk := RegWriteStringValue(HKEY_CURRENT_USER, Key, 'VerseKitSchreibprobe', '1');
    if UninstallOk then
      RegDeleteValue(HKEY_CURRENT_USER, Key, 'VerseKitSchreibprobe')
    else
      Log('No write access, left out: HKCU\' + Key);
    UninstallChecked := True;
  end;
  Result := UninstallOk;
end;

{ Was Setup started with the switch `Switch` (without a value, case does not matter)? }
function HasSwitch(const Switch: String): Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), Switch) = 0 then
    begin
      Result := True;
      Exit;
    end;
end;

{ Was Setup started with /VKUPDATE? }
function IsUpdateRun(): Boolean;
begin
  Result := HasSwitch('/VKUPDATE');
end;

{ Was Setup started with /VKKEINSTART? The player ended the program and the update came at its end: the program is
  not started again. }
function IsNoStart(): Boolean;
begin
  Result := HasSwitch('/VKKEINSTART');
end;

{ The file a switch names, only when its name is `Name`; else empty. }
function UpdateFile(const Switch, Name: String): String;
begin
  Result := ExpandConstant('{param:' + Switch + '|}');
  if CompareText(ExtractFileName(Result), Name) <> 0 then
    Result := '';
end;

{ One line in the update log, in the form the program writes: date, time and the entry. }
procedure UpdateLog(const Entry: String);
var
  Path: String;
  Lines: TArrayOfString;
begin
  Path := UpdateFile('VKPROTOKOLL', LOG_NAME);
  if Path = '' then
    Exit;
  SetArrayLength(Lines, 1);
  Lines[0] := GetDateTimeString('yyyy/mm/dd hh:nn:ss', '-', ':') + ' ' + Entry;
  SaveStringsToUTF8FileWithoutBOM(Path, Lines, True);
end;

{ Waits until every process named in /VKPIDS has ended, at most Milliseconds in all (0: only a look). True when
  they have; a process that cannot be opened counts as ended. }
function WaitForProgram(Milliseconds: DWORD): Boolean;
var
  List, Item: String;
  Comma: Integer;
  Pid: Integer;
  Handle: THandle;
  Started, Spent, Left: DWORD;
begin
  Result := True;
  List := ExpandConstant('{param:VKPIDS|}');
  Started := GetTickCount();
  while List <> '' do
  begin
    Comma := Pos(',', List);
    if Comma > 0 then
    begin
      Item := Copy(List, 1, Comma - 1);
      Delete(List, 1, Comma);
    end
    else
    begin
      Item := List;
      List := '';
    end;
    Pid := StrToIntDef(Trim(Item), 0);
    if Pid > 0 then
    begin
      Handle := OpenProcess(SYNCHRONIZE, False, Pid);
      if Handle <> 0 then
      begin
        Spent := GetTickCount() - Started;
        if Spent < Milliseconds then
          Left := Milliseconds - Spent
        else
          Left := 0;
        if WaitForSingleObject(Handle, Left) <> WAIT_OBJECT_0 then
          Result := False;
        CloseHandle(Handle);
      end;
    end;
  end;
end;

{ The exit code Setup returns, as far as the script sees it: 0 installed, 5 the installation began and was
  rolled back, 91 the program did not end, 7 stopped while preparing, 2 ended before. }
function UpdateCode(): Integer;
begin
  if Installed then
    Result := 0
  else if Installing then
    Result := 5
  else if Stuck then
    Result := CODE_OLD_STUCK
  else if Prepared then
    Result := 7
  else
    Result := 2;
end;

{ In an update the program started: the first line of this process in the update log, the sign the program
  waits for before it steps down. }
function InitializeSetup(): Boolean;
begin
  Result := True;
  if IsUpdateRun() then
    UpdateLog(LIFE_SIGN);
end;

{ The program file to start after the update: in the installation folder, else in the folder of /DIR. }
function UpdatedProgram(): String;
begin
  try
    Result := ExpandConstant('{app}\{#ProgramFile}');
  except
    Result := AddBackslash(ExpandConstant('{param:DIR|}')) + '{#ProgramFile}';
  end;
end;

{ After the installation: what was left out for lack of access, and how to catch it up; in the log, in the update
  log, and as a message (a silent run takes it without waiting). }
procedure ReportMissing();
var
  Text: String;
begin
  Text := '';
  if ShortcutsChecked and not ShortcutsOk then
    Text := Text + FmtMessage(CustomMessage('MissingShortcuts'), [ExpandConstant('{app}\{#ProgramFile}')]) + #13#10#13#10;
  if DesktopChecked and not DesktopOk then
    Text := Text + FmtMessage(CustomMessage('MissingDesktop'), [ExpandConstant('{app}\{#ProgramFile}')]) + #13#10#13#10;
  if UninstallChecked and not UninstallOk then
    Text := Text + FmtMessage(CustomMessage('MissingUninstall'), [ExpandConstant('{uninstallexe}')]) + #13#10#13#10;
  if Text = '' then
    Exit;
  Text := CustomMessage('MissingIntro') + #13#10#13#10 + Text + CustomMessage('MissingFix');
  Log('Left out for lack of access: ' + Text);
  UpdateLog('Installed without everything (access denied): see the setup log');
  SuppressibleMsgBox(Text, mbInformation, MB_OK, IDOK);
end;

{ Once the new program file is in place: the start with Windows that runs the program file of the earlier name
  runs the new one (the value keeps its name, so a switch of the task manager stays as it is), and the earlier
  program file goes. Only after the copy: a cancelled installation keeps the program that ran. }
procedure CurStepChanged(CurStep: TSetupStep);
var
  Command: String;
begin
  if CurStep = ssInstall then
  begin
    Installing := True;
    { Read before [InstallDelete] removes the shortcuts of the earlier names: a silent update renews a desktop
      shortcut that is there and brings none back that the player removed; tasks named on the command line hold. }
    DesktopLeftAway := WasInstalled and WizardSilent() and not TasksGiven() and not DesktopShortcutThere();
    if DesktopLeftAway then
      Log('Update without a desktop shortcut: none is made');
  end
  else if CurStep = ssPostInstall then
  begin
    Installed := True;
    ReportMissing();
    if not FileExists(ExpandConstant('{app}\{#ProgramFile}')) then
      Exit;
    // old-names: begin
    if RegQueryStringValue(HKEY_CURRENT_USER, RUN_KEY, '{#RunValue}', Command)
      and (Pos(Lowercase('{#OldProgramFile}'), Lowercase(Command)) > 0) then
      RegWriteStringValue(HKEY_CURRENT_USER, RUN_KEY, '{#RunValue}', '"' + ExpandConstant('{app}\{#ProgramFile}') + '"');
    // The update helper of 4.12 starts the program file it names in SCBP_EXE once the installer has ended; that
    // is the file of the earlier name. It gets a copy of the new program file instead of being removed, and the
    // next update through a helper of 5.x removes it.
    if CompareText(ExtractFileName(GetEnv('SCBP_EXE')), '{#OldProgramFile}') = 0 then
      FileCopy(ExpandConstant('{app}\{#ProgramFile}'), ExpandConstant('{app}\{#OldProgramFile}'), False)
    else if FileExists(ExpandConstant('{app}\{#OldProgramFile}')) then
      DeleteFile(ExpandConstant('{app}\{#OldProgramFile}'));
    // old-names: end
  end;
end;

{ At the end of an update the program started: the exit code and the log lines for the program. Once the
  processes of /VKPIDS have ended: the lock removed, and the program started again, the new one or, after a
  cancelled or failed installation, the old one. While one of them still runs, nothing is started (it would run
  twice) and the lock stays with whoever holds it. }
procedure DeinitializeSetup();
var
  Code, StartCode: Integer;
  Path, Exe: String;
begin
  if not IsUpdateRun() then
    Exit;
  Code := UpdateCode();
  UpdateLog(Format('Installer finished, exit code %d', [Code]));
  Path := UpdateFile('VKERGEBNIS', RESULT_NAME);
  if (Path <> '') and not SaveStringToFile(Path, IntToStr(Code) + #13#10, False) then
    UpdateLog('Exit code not written');
  if not WaitForProgram(0) then
  begin
    UpdateLog('The program still runs - not started again');
    Exit;
  end;
  Path := UpdateFile('VKSPERRE', LOCK_NAME);
  if Path <> '' then
    DeleteFile(Path);
  if IsNoStart() then
  begin
    UpdateLog('The program was ended by the player - not started again');
    Exit;
  end;
  Exe := UpdatedProgram();
  if not FileExists(Exe) then
    UpdateLog('No program to start: ' + Exe)
  else
  begin
    UpdateLog('Starting the program ' + Exe);
    if not Exec(Exe, '', ExtractFileDir(Exe), SW_SHOWNORMAL, ewNoWait, StartCode) then
      UpdateLog('Start failed: ' + SysErrorMessage(StartCode));
  end;
end;

{ The filter for taskkill and tasklist that keeps them to the Windows session of this process: the installation is
  the user's own, and the program of another user signed in on this computer is none of its business. Empty when
  the session cannot be asked. }
function SessionFilter(): String;
var
  Session: DWORD;
begin
  Result := '';
  if ProcessIdToSessionId(GetCurrentProcessId(), Session) then
    Result := '/FI "SESSION eq ' + IntToStr(Session) + '" ';
end;

{ Ends every process of the program file, under its name and under the earlier one, in this session once; returns
  the exit code of taskkill. }
function EndProgram(): Integer;
var
  Code: Integer;
begin
  Result := -1;
  // old-names: begin
  if Exec(ExpandConstant('{sys}\taskkill.exe'), '/F ' + SessionFilter() + '/IM {#ProgramFile} /IM {#OldProgramFile}', '',
      SW_HIDE, ewWaitUntilTerminated, Code) then
    // old-names: end
    Result := Code;
end;

{ Ends the program three times with a short pause: the start with Windows can bring it up again right after. }
procedure EndProgramThrice();
var
  I: Integer;
begin
  for I := 1 to 3 do
  begin
    EndProgram();
    if I < 3 then
      Sleep(600);
  end;
end;

{ Does a process of the program file `Name` run in this session? Asks the process list, which also shows processes
  this one may not end, such as one started as administrator. PROGRAM_UNKNOWN when the list cannot be had. }
function ListedState(const Name: String): Integer;
var
  List: String;
  Code: Integer;
  Lines: AnsiString;
begin
  Result := PROGRAM_UNKNOWN;
  List := ExpandConstant('{tmp}\processes.csv');
  DeleteFile(List);
  if Exec(ExpandConstant('{cmd}'), '/C ""' + ExpandConstant('{sys}\tasklist.exe') + '" ' + SessionFilter() +
      '/FI "IMAGENAME eq ' + Name + '" /FO CSV /NH > "' + List + '""', '', SW_HIDE, ewWaitUntilTerminated, Code)
    and (Code = 0) and LoadStringFromFile(List, Lines) then
  begin
    if Pos('"' + Lowercase(Name) + '"', Lowercase(String(Lines))) > 0 then
      Result := PROGRAM_RUNS
    else
      Result := PROGRAM_GONE;
  end;
end;

{ Does a process of the program file still run in this session, under its name or under the earlier one?
  PROGRAM_UNKNOWN when the list cannot be had. A check setup takes the answer from /VKLAEUFTNOCH (runs, as a
  program it may not end) and /VKLISTEFEHLT (unknown). }
function ProgramState(): Integer;
begin
#ifdef TestRun
  if HasSwitch('/VKLAEUFTNOCH') then
  begin
    Result := PROGRAM_RUNS;
    Exit;
  end;
  if HasSwitch('/VKLISTEFEHLT') then
  begin
    Result := PROGRAM_UNKNOWN;
    Exit;
  end;
  { The program came back after the check at the start of the uninstall. }
  if HasSwitch('/VKLAEUFTWIEDER') and UninstallStarted then
  begin
    Result := PROGRAM_RUNS;
    Exit;
  end;
#endif
  Result := ListedState('{#ProgramFile}');
  // old-names: begin
  if Result = PROGRAM_GONE then
    Result := ListedState('{#OldProgramFile}');
  // old-names: end
end;

{ The state once the program has had time to go: asks again every PROCESS_POLL milliseconds for at most
  PROCESS_WAIT while it still runs, since a process ended by force takes a moment to leave the list. }
function StateAfterEnd(): Integer;
var
  Started: DWORD;
begin
  Started := GetTickCount();
  Result := ProgramState();
  while (Result = PROGRAM_RUNS) and (GetTickCount() - Started < PROCESS_WAIT) do
  begin
    Sleep(PROCESS_POLL);
    Result := ProgramState();
  end;
end;

{ Ends the program and makes sure it has ended. While it still runs (it was started as administrator, and this
  process may not end it), and with `UnknownStops` also while nobody can tell, the user is asked to end it and
  retry; a silent run gets the default answer and stops. True once it has ended, or nobody can tell and
  `UnknownStops` is not set. }
function ProgramEnded(UnknownStops: Boolean): Boolean;
var
  State: Integer;
  Text: String;
begin
  EndProgramThrice();
  State := StateAfterEnd();
  while (State = PROGRAM_RUNS) or ((State = PROGRAM_UNKNOWN) and UnknownStops) do
  begin
    if State = PROGRAM_RUNS then
      Text := CustomMessage('StillRunning')
    else
      Text := CustomMessage('CannotCheck');
    if SuppressibleMsgBox(Text, mbError, MB_RETRYCANCEL, IDCANCEL) <> IDRETRY then
    begin
      Result := False;
      Exit;
    end;
    EndProgramThrice();
    State := StateAfterEnd();
  end;
  Result := True;
end;

{ Right before the files are copied. In an update the program started: first the wait until its processes have
  ended by themselves; one that has not ended after WAIT_MILLISECONDS stops the update (it is never ended by
  force: it may be writing). Then, over an existing installation or while the program runs, the program is ended
  three times with a short pause, because the start with Windows can bring it up again after the Restart Manager
  closed it. One that still runs then (started as administrator: neither this process nor the Restart Manager may
  end it) stops Setup before any file is copied, after the user was asked to end it. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  if IsUpdateRun() then
  begin
    UpdateLog('Waiting for the program to exit');
    if WaitForProgram(WAIT_MILLISECONDS) then
      UpdateLog('Old version has exited')
    else
    begin
      UpdateLog('The old version does not exit - nothing installed');
      Stuck := True;
      Result := 'VerseKit did not exit.';
      Exit;
    end;
  end;
  // old-names: begin
  WasInstalled := FileExists(ExpandConstant('{app}\{#ProgramFile}'))
    or FileExists(ExpandConstant('{app}\{#OldProgramFile}'));
  // old-names: end
  { A process list that cannot be read does not stop Setup or the update: the program was ended as always, and only
    one that is seen to run on stops it. }
  if (WasInstalled or (ProgramState() = PROGRAM_RUNS)) and not ProgramEnded(False) then
  begin
    { The file of a running program cannot be replaced (access denied): stopped here, nothing is half installed. }
    if IsUpdateRun() then
      UpdateLog('The program does not exit (started as administrator?) - nothing installed');
    Stuck := True;
    Result := CustomMessage('StillRunningSilent');
    Exit;
  end;
  Prepared := True;
end;

{ Removes the start with Windows under every name the program and the installers wrote, whoever wrote it; only
  the values, never the Run key. }
procedure RemoveStartWithWindows();
begin
  RegDeleteValue(HKEY_CURRENT_USER, RUN_KEY, '{#RunValue}');
  // old-names: begin
#ifndef TestRun
  RegDeleteValue(HKEY_CURRENT_USER, RUN_KEY, 'Verse-Kit');
  RegDeleteValue(HKEY_CURRENT_USER, RUN_KEY, 'SC BP Watcher');
#endif
  // old-names: end
end;

{ Runs the installed program with `Switch` on the player's data and returns its exit code, -1 when it could not be
  started. A check setup runs it only on the copy of the data named by /VKDATEN (`--daten`, writing locked to it),
  never on the data of the computer it runs on, and not at all without it. }
function RunOnData(const Switch: String): Integer;
var
  Arguments: String;
  Code: Integer;
begin
  Result := -1;
  Arguments := Switch;
#ifdef TestRun
  if ExpandConstant('{param:VKDATEN|}') = '' then
    Exit;
  Arguments := Arguments + ' --daten ' + AddQuotes(ExpandConstant('{param:VKDATEN|}'));
#endif
  if Exec(ExpandConstant('{app}\{#ProgramFile}'), Arguments, ExpandConstant('{app}'), SW_HIDE,
      ewWaitUntilTerminated, Code) then
    Result := Code;
end;

{ The places with the player's own data, as the program finds them (`data_removal::PLACES_SWITCH`), one per line
  and indented for the question: `Clear` the ones it clears, `Kept` the data folders on the network it leaves
  (a line that begins with `data_removal::NETWORK_MARK`). Empty both when the program cannot name them (the data
  folder named from outside). }
procedure DataPlaces(var Clear, Kept: String);
var
  List, Line: String;
  Lines: TArrayOfString;
  I: Integer;
begin
  Clear := '';
  Kept := '';
  List := ExpandConstant('{tmp}\places.txt');
  if (RunOnData('--eigene-daten-orte ' + AddQuotes(List)) <> 0) or not LoadStringsFromFile(List, Lines) then
    Exit;
  for I := 0 to GetArrayLength(Lines) - 1 do
  begin
    Line := Trim(Lines[I]);
    if Line = '' then
      Continue;
    if Copy(Line, 1, 1) = '-' then
      Kept := Kept + '    ' + Copy(Line, 2, Length(Line) - 1) + #13#10
    else
      Clear := Clear + '    ' + Line + #13#10;
  end;
end;

{ The backup before the own data go: the player is asked (the default answer is "yes"), the program makes it next
  to the data folder (`data_removal::BACKUP_SWITCH`) and reads it back, and the player is told where it lies. A
  check setup makes it only with /VKDATENSICHERN. Returns False when the data must NOT go: the backup was wanted
  and could not be made, so the data stay where they are and the player is told. No data to save is no reason to
  stop. }
function BackupBeforeRemoval(): Boolean;
var
  Wanted: Boolean;
  Answer, Made, Said: String;
  Lines: TArrayOfString;
  Code, Count, I: Integer;
begin
  Result := True;
#ifdef TestRun
  Wanted := HasSwitch('/VKDATENSICHERN');
#else
  Wanted := MsgBox(CustomMessage('BackupQuestion'), mbConfirmation, MB_YESNO or MB_DEFBUTTON1) = IDYES;
#endif
  if not Wanted then
    Exit;
  UninstallProgressForm.StatusLabel.Caption := CustomMessage('BackingUp');
  Answer := ExpandConstant('{tmp}\backup.txt');
  Code := RunOnData('--eigene-daten-sichern ' + AddQuotes(Answer));
  Made := '';
  Count := 0;
  if (Code = 0) and LoadStringsFromFile(Answer, Lines) then
    for I := 0 to GetArrayLength(Lines) - 1 do
      if Trim(Lines[I]) <> '' then
      begin
        if Count > 0 then
          Made := Made + #13#10;
        Made := Made + Trim(Lines[I]);
        Count := Count + 1;
      end;
  if Count > 0 then
  begin
    { One file for the data folder, and one more for each other data folder that is removed too. }
    if Count > 1 then
      Said := CustomMessage('BackupsMade')
    else
      Said := CustomMessage('BackupMade');
    SuppressibleMsgBox(FmtMessage(Said, [Made]), mbInformation, MB_OK, IDOK);
  end
  else if Code <> 3 then
  begin
    SuppressibleMsgBox(CustomMessage('BackupFailed'), mbError, MB_OK, IDOK);
    Result := False;
  end;
end;

{ The question whether the player's own data go too, with their places; asked only when uninstalling by hand,
  "No" is the default. A silent uninstall never removes them. A check setup takes the answer "yes" from
  /VKDATENLOESCHEN, without a question. Then the program removes them itself, only its own files
  (`data_removal::SWITCH`); it runs from the installation folder while its file is still there, so this comes
  before the files of the installation go. }
procedure OfferDataRemoval();
var
  Clear, Kept, Note: String;
  Chosen: Boolean;
begin
  Chosen := False;
#ifdef TestRun
  Chosen := HasSwitch('/VKDATENLOESCHEN');
#endif
  if UninstallSilent() and not Chosen then
    Exit;
  DataPlaces(Clear, Kept);
  Note := '';
  if Kept <> '' then
    Note := FmtMessage(CustomMessage('NetworkStays'), [Kept]) + #13#10;
  if Clear = '' then
  begin
    { Nothing to remove; a data folder on the network is named so the user knows it stays. }
    if (Note <> '') and not Chosen then
      MsgBox(Note, mbInformation, MB_OK);
    Exit;
  end;
  if not Chosen then
    Chosen := MsgBox(FmtMessage(CustomMessage('DeleteDataQuestion'), [Clear, Note]), mbConfirmation,
      MB_YESNO or MB_DEFBUTTON2) = IDYES;
  if not Chosen then
    Exit;
  if not BackupBeforeRemoval() then
    Exit;
  UninstallProgressForm.StatusLabel.Caption := CustomMessage('DeletingData');
  if RunOnData('--eigene-daten-loeschen') <> 0 then
    SuppressibleMsgBox(CustomMessage('DeleteDataFailed'), mbInformation, MB_OK, IDOK);
end;

{ At the start of the uninstall: the program ended and checked to have ended, since the file of a running program
  cannot be removed (access denied) and would stay behind. A program that still runs, or a process list that cannot
  be read, stops the uninstall before anything is removed (False here is the documented way to stop it). }
function InitializeUninstall(): Boolean;
begin
  Result := ProgramEnded(True);
  UninstallStarted := Result;
end;

{ Before the files go: the program ended and checked once more (the start with Windows may have brought it back
  while the user confirmed); one that runs again and cannot be ended stops the uninstall here, before anything is
  removed (Inno's help on Abort names this step). Then the start with Windows removed, and the question about the
  player's data. After the files: the start with Windows once more. }
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
  begin
    if not ProgramEnded(True) then
      Abort;
    RemoveStartWithWindows();
    OfferDataRemoval();
  end
  else if CurUninstallStep = usPostUninstall then
    RemoveStartWithWindows();
end;
