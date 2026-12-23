# Abre o assistente (foto), instala em silêncio e abre o programa instalado. Falha se ele fechar ou não desenhar a janela.
param([string]$Setup, [string]$Fotos, [string]$Prefixo = "nova", [switch]$SemLog)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
New-Item -ItemType Directory -Force $Fotos | Out-Null

function Foto($nome) {
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $img = New-Object System.Drawing.Bitmap($b.Width, $b.Height)
    $g = [System.Drawing.Graphics]::FromImage($img)
    $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $img.Save((Join-Path $Fotos "$Prefixo-tela-$nome.png"))
    $g.Dispose(); $img.Dispose()
}

$assistente = Start-Process $Setup -PassThru
Start-Sleep -Seconds 8
Foto "instalador"
Get-Process | Where-Object { $_.ProcessName -like "FinanceFlow-Setup*" -or $_.ProcessName -like "antiga*" } | Stop-Process -Force
Start-Sleep -Seconds 2

$instalar = Start-Process $Setup -ArgumentList "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART" -Wait -PassThru
if ($instalar.ExitCode -ne 0) { throw "a instalação falhou: $($instalar.ExitCode)" }
$exe = "$env:LOCALAPPDATA\Programs\MorfyLabs\FinanceFlow\FinanceFlow.exe"
$log = "$env:LOCALAPPDATA\MorfyLabs\FinanceFlow\financeflow.log"
Remove-Item $log -ErrorAction SilentlyContinue

$app = Start-Process $exe -PassThru
Start-Sleep -Seconds 20
Foto "app"
if (Test-Path $log) { Get-Content $log -Encoding utf8 }
if ($app.HasExited) { throw "o programa fechou sozinho (código $($app.ExitCode))" }
$desenhou = (Test-Path $log) -and (Select-String -Path $log -Pattern "Janela desenhada" -Quiet)
Stop-Process -Id $app.Id -Force
if (-not $SemLog -and -not $desenhou) { throw "o programa não desenhou a janela" }
Write-Host "OK: instalado e aberto."
