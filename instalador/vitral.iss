; Instalador de Vitral, solo para el usuario y sin permisos de administrador.
; Se compila con Inno Setup, después de `cargo build --release --workspace`:
;   python instalador\licencias.py target\LICENCIAS-DE-TERCEROS.txt
;   ISCC.exe instalador\vitral.iss

#define Exe "..\target\release\vitral.exe"
#define Version GetVersionNumbersString(Exe)
#define Version Copy(Version, 1, RPos(".", Version) - 1)

[Setup]
AppId={{8D0C5C39-2B0D-4B8E-9E0E-71B2A1C0B501}
AppName=Vitral
AppVersion={#Version}
AppVerName=Vitral {#Version}
AppPublisher=K31NER
VersionInfoVersion={#Version}
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\Vitral
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
OutputDir=..\target
OutputBaseFilename=Vitral-{#Version}-instalador
SetupIconFile=..\assets\icono.ico
UninstallDisplayIcon={app}\vitral.exe
WizardStyle=modern dynamic
Compression=lzma2/max
SolidCompression=yes
; De cerrar Vitral se encarga él mismo: ver PrepareToInstall.
CloseApplications=no

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "escritorio"; Description: "{cm:CreateDesktopIcon}"

[Files]
Source: "{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\vitral-panel.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\LICENCIAS-DE-TERCEROS.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Vitral"; Filename: "{app}\vitral.exe"
Name: "{autodesktop}\Vitral"; Filename: "{app}\vitral.exe"; Tasks: escritorio

[Registry]
; La escribe el panel al activar «Iniciar con Windows»; al desinstalar se quita.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Vitral"; Flags: uninsdeletevalue dontcreatekey

[Run]
Filename: "{app}\vitral.exe"; Flags: nowait

[Code]
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  R: Integer;
begin
  R := 1;
  { Con el programa nuevo, por si el que está abierto es de otra carpeta. }
  ExtractTemporaryFile('vitral.exe');
  Exec(ExpandConstant('{tmp}\vitral.exe'), '--mostrar-todo', '', SW_HIDE, ewWaitUntilTerminated, R);
  Result := '';
  if R <> 0 then
    Result := 'No se han podido devolver al escritorio todas las carpetas agrupadas. Cierra Vitral desde su icono e inténtalo de nuevo.';
end;

{ Primero devuelve las carpetas agrupadas; si no puede, no se desinstala. }
function InitializeUninstall(): Boolean;
var
  R: Integer;
begin
  Result := Exec(ExpandConstant('{app}\vitral.exe'), '--mostrar-todo', '', SW_HIDE, ewWaitUntilTerminated, R) and (R = 0);
  if not Result then
    SuppressibleMsgBox('No se han podido devolver al escritorio todas las carpetas agrupadas. Cierra Vitral desde su icono e inténtalo de nuevo.', mbError, MB_OK, IDOK);
end;
