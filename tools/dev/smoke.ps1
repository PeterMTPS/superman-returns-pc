<#
Runs the port in a window, presses keys and takes screenshots on a schedule, then closes it.
  smoke.ps1 -Seconds 60 -Shots 10,20,40 -Keys "25:Return,30:Space,35:W*2000" [-Extra "--log.level=debug"]
Keys are only sent while the game window is in the foreground.
-Measure "90,120" also records CPU time per thread and the GPU load at those times (profile.txt).
#>
param([int]$Seconds = 40, [string]$Shots = "15,30", [string]$Keys = '', [string]$Config = 'Release',
      [string]$Extra = '', [string]$Name = 'smoke', [string]$Measure = '', [int]$Window = 10)
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot)
$out = Join-Path $root "logs\$Name"; New-Item -ItemType Directory -Force $out | Out-Null
Get-ChildItem $out -File | Remove-Item -Confirm:$false
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class W {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern uint MapVirtualKey(uint c, uint t);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr x);
}
'@
[void][W]::SetProcessDPIAware()
$vk = @{Return=0x0D; Space=0x20; Back=0x08; Tab=0x09; Escape=0x1B; Up=0x26; Down=0x28; Left=0x25; Right=0x27; Shift=0x10}
function Get-Vk($n) { if ($vk.ContainsKey($n)) { $vk[$n] } else { [int][char]$n.ToUpper() } }
$exe = Join-Path $root "out\build\win-amd64\$Config\superman_returns.exe"
$a = @('--ui.fullscreen=false', "--app.log_root=$out") + ($Extra -split ' ' | Where-Object { $_ })
$p = Start-Process $exe -ArgumentList ($a | ForEach-Object { '"' + $_ + '"' }) -PassThru -WorkingDirectory (Split-Path $exe) -RedirectStandardError "$out\stderr.txt" -RedirectStandardOutput "$out\stdout.txt"
[void]$p.Handle
if ($Measure) {
  Start-Process powershell -WindowStyle Hidden -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSScriptRoot\profile.ps1`"", '-At', "`"$Measure`"", '-Window', $Window, '-Out', "`"$out`""
}
$events = @()
foreach ($s in ($Shots -split "," | ForEach-Object { [int]$_ })) { $events += [pscustomobject]@{T=[double]$s; K='shot'; V=$s; H=0} }
foreach ($k in ($Keys -split ',' | Where-Object { $_ })) {
  $t, $r = $k -split ':', 2; $n, $h = $r -split '\*', 2
  $events += [pscustomobject]@{T=[double]$t; K='key'; V=$n; H=$(if ($h) { [int]$h } else { 120 })}
}
$sw = [Diagnostics.Stopwatch]::StartNew(); $peak = 0
function Wait-Until($t) { while ($sw.Elapsed.TotalSeconds -lt $t -and -not $p.HasExited) { Start-Sleep -Milliseconds 50 }; -not $p.HasExited }
foreach ($e in ($events | Sort-Object T)) {
  if (-not (Wait-Until $e.T)) { break }
  $p.Refresh(); $h = $p.MainWindowHandle; $peak = [math]::Max($peak, $p.WorkingSet64)
  if ($h -eq 0) { "t=$($e.T) no window"; continue }
  if ($e.K -eq 'key') {
    if ([W]::GetForegroundWindow() -ne $h) { [void][W]::SetForegroundWindow($h); Start-Sleep -Milliseconds 150 }
    if ([W]::GetForegroundWindow() -ne $h) { "t=$($e.T) key $($e.V) skipped, window not in foreground"; continue }
    $c = [byte](Get-Vk $e.V); $s = [byte][W]::MapVirtualKey($c, 0); $x = $(if ($c -in 0x25..0x28) { 1 } else { 0 })
    [W]::keybd_event($c, $s, $x, [UIntPtr]::Zero); Start-Sleep -Milliseconds $e.H; [W]::keybd_event($c, $s, $x -bor 2, [UIntPtr]::Zero)
  } else {
    $r = New-Object W+RECT; [void][W]::GetClientRect($h, [ref]$r)
    if ($r.R -lt 8) { "t=$($e.T) window minimised"; continue }
    $b = New-Object Drawing.Bitmap $r.R, $r.B; $g = [Drawing.Graphics]::FromImage($b); $dc = $g.GetHdc()
    [void][W]::PrintWindow($h, $dc, 3); $g.ReleaseHdc($dc)
    $small = New-Object Drawing.Bitmap $b, 960, ([int](960 * $r.B / $r.R)); $small.Save("$out\t$('{0:000}' -f $e.V).png"); $g.Dispose(); $b.Dispose(); $small.Dispose()
    "t=$($e.T) shot"
  }
}
$alive = Wait-Until $Seconds
if ($alive) { "alive at $Seconds s, peak $([int]($peak/1MB)) MB, cpu $([int]$p.TotalProcessorTime.TotalSeconds) s"; [void]$p.CloseMainWindow(); if (-not $p.WaitForExit(8000)) { $p.Kill(); 'killed' } else { "closed, exit $($p.ExitCode)" } }
else { "EXITED at $([int]$sw.Elapsed.TotalSeconds) s, code 0x$('{0:X8}' -f $p.ExitCode)" }
