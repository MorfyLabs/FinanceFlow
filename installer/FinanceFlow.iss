; Instalador do FinanceFlow (só para o usuário atual, sem pedir administrador).
; Os dados ficam em {localappdata}\MorfyLabs\FinanceFlow e não são tocados ao atualizar nem ao desinstalar.
#ifndef MyAppVersion
  #define MyAppVersion "0.1.1"
#endif

[Setup]
AppId={{8D0B6C52-6E0E-4E0B-9C2B-3F4B9D1A7C21}
AppName=FinanceFlow
AppVersion={#MyAppVersion}
AppPublisher=MorfyLabs
AppPublisherURL=https://github.com/MorfyLabs/FinanceFlow
VersionInfoVersion={#MyAppVersion}
DefaultDirName={localappdata}\Programs\MorfyLabs\FinanceFlow
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir=..\artifacts
OutputBaseFilename=FinanceFlow-Setup-{#MyAppVersion}
SetupIconFile=..\crates\app\assets\financeflow.ico
UninstallDisplayIcon={app}\FinanceFlow.exe
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern dark
WizardImageFile=img\lado-100.png,img\lado-200.png,img\lado-300.png
WizardSmallImageFile=img\canto-100.png,img\canto-200.png,img\canto-300.png
DisableWelcomePage=no
CloseApplications=yes

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Messages]
brazilianportuguese.WelcomeLabel1=Bem-vindo ao FinanceFlow
brazilianportuguese.WelcomeLabel2=Vendas, estoque e financeiro da sua loja num lugar só, com os dados guardados no seu computador.%n%nVersão {#MyAppVersion}
brazilianportuguese.FinishedHeadingLabel=FinanceFlow instalado
brazilianportuguese.FinishedLabelNoIcons=Comece cadastrando os produtos em Estoque e depois registre as vendas.
brazilianportuguese.FinishedLabel=Comece cadastrando os produtos em Estoque e depois registre as vendas.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\release\FinanceFlow.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\crates\app\assets\fonts\LICENSE-Inter.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\FinanceFlow"; Filename: "{app}\FinanceFlow.exe"
Name: "{autodesktop}\FinanceFlow"; Filename: "{app}\FinanceFlow.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\FinanceFlow.exe"; Description: "{cm:LaunchProgram,FinanceFlow}"; Flags: nowait postinstall skipifsilent
