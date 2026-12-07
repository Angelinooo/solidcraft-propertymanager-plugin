param([switch]$Disattiva,[switch]$TestMode)
$ErrorActionPreference='Stop'
$installDir=if($TestMode){Join-Path $env:TEMP 'SolidCraft-vincoli-test'}else{Join-Path $env:LOCALAPPDATA 'SolidCraft\VincoliAuto'}
$regPath=if($TestMode){'HKCU:\Software\CodexSolidCraftVincoliTest'}else{'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'}
$name='SolidCraftVincoliAutomatico'
try {
 if($Disattiva){
  if(Test-Path -LiteralPath $regPath){Remove-ItemProperty -LiteralPath $regPath -Name $name -ErrorAction SilentlyContinue}
  if(!$TestMode){Get-CimInstance Win32_Process -Filter "Name='powershell.exe'" | Where-Object { $_.CommandLine -and $_.CommandLine.Contains((Join-Path $installDir 'Assistente-automatico.ps1')) } | ForEach-Object {Stop-Process -Id $_.ProcessId -ErrorAction SilentlyContinue}}
  Write-Host 'Automatic startup disabled.'
 }else{
  if(!$TestMode){Get-CimInstance Win32_Process -Filter "Name='powershell.exe'" | Where-Object { $_.CommandLine -and $_.CommandLine.Contains((Join-Path $installDir 'Assistente-automatico.ps1')) } | ForEach-Object {Stop-Process -Id $_.ProcessId -ErrorAction SilentlyContinue}}
  New-Item -ItemType Directory -Force -Path $installDir | Out-Null
  $dest=Join-Path $installDir 'Assistente-automatico.ps1'
  Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'Assistente-automatico.ps1') -Destination $dest -Force
  if(!(Test-Path -LiteralPath $regPath)){New-Item -Path $regPath -Force | Out-Null}
  $exe=Join-Path $installDir 'PropertyManager-start-hidden.exe'
  Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'PropertyManager-start-hidden.exe') -Destination $exe -Force
  $command='"{0}"' -f $exe
  New-ItemProperty -LiteralPath $regPath -Name $name -Value $command -PropertyType String -Force | Out-Null
  if(!$TestMode){Start-Process -FilePath $exe -WindowStyle Hidden}
  Write-Host 'Automatic startup enabled for this user.'
 }
} catch {Write-Host ("Error: {0}" -f $_.Exception.Message); exit 1}
