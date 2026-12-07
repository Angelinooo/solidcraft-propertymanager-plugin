$created = $false
$mutexName = if ($env:VINCOLI_TEST_MUTEX) { $env:VINCOLI_TEST_MUTEX } else { 'Local\SolidCraftVincoliAuto032' }
$singleInstance = [System.Threading.Mutex]::new($true, $mutexName, [ref]$created)
if (-not $created) { exit 0 }
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System.Runtime.InteropServices;
public static class PropertyManagerInput {
    [DllImport("user32.dll")] public static extern short GetAsyncKeyState(int key);
}
'@
function Test-PointerDown {
  foreach($button in @(1,2,4,5,6)){if(([int][PropertyManagerInput]::GetAsyncKeyState($button) -band 0x8000) -ne 0){return $true}}
  return $false
}
$root = if ($env:VINCOLI_CONTROL_DIR) { $env:VINCOLI_CONTROL_DIR } else { Join-Path $env:LOCALAPPDATA 'SolidCraft\control' }
$plugin = if ($env:VINCOLI_PLUGIN_DIR) { $env:VINCOLI_PLUGIN_DIR } else { Join-Path $env:LOCALAPPDATA 'SolidCraft\plugins\pannello-vincoli' }
$client = $null
$counter = 0
function Connect-App {
  $portPath = Join-Path $root 'current.port'
  if (!(Test-Path -LiteralPath $portPath)) { throw 'SolidCraft control channel unavailable. Enable agent access in Preferences.' }
  $port = [int]((Get-Content -LiteralPath $portPath -Raw).Trim())
  $token = (Get-Content -LiteralPath (Join-Path $root "$port.token") -Raw).Trim()
  $script:client = [System.Net.Sockets.TcpClient]::new()
  $script:client.ReceiveTimeout = 5000; $script:client.SendTimeout = 5000
  $script:client.Connect('127.0.0.1',$port)
  $stream=$script:client.GetStream()
  $script:reader=[System.IO.StreamReader]::new($stream,[System.Text.Encoding]::UTF8)
  $script:writer=[System.IO.StreamWriter]::new($stream,[System.Text.UTF8Encoding]::new($false));$script:writer.AutoFlush=$true
  $script:counter=0;$script:firstToken=$token
}
function Request([string]$method,$params) {
  $script:counter++
  $request=@{id=$script:counter;method=$method;params=$params}
  if($script:counter -eq 1){$request.token=$script:firstToken;$script:firstToken=$null}
  $script:writer.WriteLine(($request|ConvertTo-Json -Depth 50 -Compress))
  do {$line=$script:reader.ReadLine(); if($null -eq $line){throw 'Connection closed.'};$answer=$line|ConvertFrom-Json} while($answer.id -ne $script:counter)
  if(!$answer.ok){throw [string]$answer.error}; return $answer.result
}
function Command([string]$command,$params) {return Request 'engine.execute' @{command=$command;params=$params}}
function Selection-Identity($items) {
  $out=@();foreach($x in $items){$out+=@{type=$x.type;id=$x.id;sketch=$x.sketch}};return ,$out
}
$script:previousTab = $null
$script:lastSwitchKey = ''
function Update-PanelTab($items,$documentId) {
  $valid=@($items).Count -gt 0 -and @($items | Where-Object { $_.type -notin @('sketch_curve','sketch_point','sketch_constraint') -or ($_.type -ne 'sketch_constraint' -and !$_.sketch) }).Count -eq 0
  $activeSketch=$null
  if($valid){
    $doc=Command 'document.inspect' @{measure=$false;timeline=$false;bodies=$false;sketches=$false}
    $activeSketch=$doc.active_sketch
    $valid=$null -ne $activeSketch -and @($items | Where-Object { $_.type -ne 'sketch_constraint' -and $_.sketch -ne $activeSketch }).Count -eq 0
  }
  $key=@{document_id=$documentId;selection=(Selection-Identity $items);active=$valid}|ConvertTo-Json -Depth 20 -Compress
  if($key -eq $script:lastSwitchKey){return}
  $layout=Command 'panel.list' @{}
  $panel='plugin.z2vhkxulwspvrzwfhaiy3ov5n33e2po6d24b2b6rmthekbex7v7q'
  $section=@($layout.state.layout.sections | Where-Object { ($_.tabs -contains $panel) -and ($_.tabs -contains 'browser') }) | Select-Object -First 1
  if($null -eq $section){$script:lastSwitchKey=$key;return}
  if($valid){
    if($section.active -ne $panel){$script:previousTab=$section.active;$null=Command 'panel.activate' @{target=@{type='instance';id=$panel}}}
    elseif(!$script:previousTab){$script:previousTab='browser'}
  }elseif($section.active -eq $panel){
    $target=if($script:previousTab -and ($section.tabs -contains $script:previousTab)){$script:previousTab}else{'browser'}
    $null=Command 'panel.activate' @{target=@{type='instance';id=$target}}
    $script:previousTab=$null
  }else{$script:previousTab=$null}
  $script:lastSwitchKey=$key
}
while ($true) {
 try {
  Connect-App
  $info=Command 'plugin.inspect' @{path=$plugin}
  if($info.manifest.id -ne 'pannello-vincoli' -or $info.manifest.version -ne '0.3.4'){throw 'Install PropertyManager 0.3.3 first.'}
  $approval=$info.approval
  Write-Host 'Automatic updates active. Close this window or press Ctrl+C to stop.'
  $last=''
  $lastRevisionKey=''
  $candidate=''
  $quiet=[System.Diagnostics.Stopwatch]::StartNew()
  $held=[System.Diagnostics.Stopwatch]::new()
  $wasDown=$false
  $settleMs=35
  $script:previousTab=$null
  $script:lastSwitchKey=''
  while($true){
   if(Test-PointerDown){if(!$wasDown){$wasDown=$true;$held.Restart()};$candidate='';$quiet.Restart();Start-Sleep -Milliseconds 25;continue}
   if($wasDown){$settleMs=if($held.ElapsedMilliseconds -ge 180){400}else{35};$wasDown=$false;$candidate='';$quiet.Restart()}
   $revision=Command 'document.revision' @{}
   $sel=@((Command 'selection.get' @{detail=$true}).items)
   $identity=Selection-Identity $sel
   $revisionKey=('{0}:{1}' -f $revision.document_id,$revision.revision)
   $state=@{document_id=$revision.document_id;revision=$revision.revision;selection=$identity}|ConvertTo-Json -Depth 20 -Compress
   if($state -ne $candidate){$candidate=$state;$quiet.Restart()}
   if($state -eq $last -and $quiet.ElapsedMilliseconds -ge $settleMs){$settleMs=35}
   $delayMs=if($lastRevisionKey -and $revisionKey -ne $lastRevisionKey){[Math]::Max($settleMs,220)}else{$settleMs}
   if($state -ne $last -and $quiet.ElapsedMilliseconds -ge $delayMs -and !(Test-PointerDown)){
    try { $reply=Command 'pannello-vincoli.sync' @{approval=$approval;params=@{revision=$revision;selection=$identity}}; if ($reply.result.stale -ne $true) { $last=$state; $lastRevisionKey=$revisionKey; try { Update-PanelTab $sel $revision.document_id } catch { Write-Host ("Panel switch deferred: {0}" -f $_.Exception.Message); $script:lastSwitchKey=''; $last='' };Write-Host ("Selection updated: {0} entities." -f $sel.Count) } }
    catch {Write-Host ("Update deferred: {0}" -f $_.Exception.Message)}
   }
   Start-Sleep -Milliseconds 25
  }
 } catch {Write-Host ("Waiting for SolidCraft: {0}" -f $_.Exception.Message);Start-Sleep -Seconds 3}
 finally {if($client){$client.Close();$client=$null}}
}





