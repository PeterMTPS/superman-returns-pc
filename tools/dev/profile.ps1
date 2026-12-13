<#
Samples a running port: CPU time of each thread, and the load of the NVIDIA card.
  profile.ps1 -At 60,120 -Window 5 -Out logs\run
Waits for the game to start. -At is in seconds after that. Only reads, never changes the process.
#>
param([string]$At = '60', [int]$Window = 5, [string]$Out = '', [int]$Top = 16)
$ErrorActionPreference = 'Stop'
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class T {
  [DllImport("kernel32.dll")] static extern IntPtr OpenThread(uint access, bool inherit, uint id);
  [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
  [DllImport("kernel32.dll")] static extern int GetThreadDescription(IntPtr h, out IntPtr text);
  [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr p);
  public static string Name(uint id) {
    IntPtr h = OpenThread(0x0800, false, id), text; if (h == IntPtr.Zero) return "";
    string s = ""; if (GetThreadDescription(h, out text) >= 0) { s = Marshal.PtrToStringUni(text); LocalFree(text); }
    CloseHandle(h); return s;
  }
}
'@
$deadline = (Get-Date).AddSeconds(60)
do { $p = Get-Process superman_returns -ErrorAction SilentlyContinue | Select-Object -First 1; Start-Sleep -Milliseconds 200 } while (-not $p -and (Get-Date) -lt $deadline)
if (-not $p) { 'the game did not start'; exit 1 }
function Get-Times { $m = @{}; $p.Refresh(); foreach ($t in $p.Threads) { try { $m[$t.Id] = $t.TotalProcessorTime.TotalMilliseconds } catch {} }; $m }
$report = foreach ($s in ($At -split ',' | ForEach-Object { [int]$_ })) {
  while (((Get-Date) - $p.StartTime).TotalSeconds -lt $s -and -not $p.HasExited) { Start-Sleep -Milliseconds 100 }
  if ($p.HasExited) { "t=$s the game has exited"; break }
  $a = Get-Times; $sw = [Diagnostics.Stopwatch]::StartNew(); $gpu = @()
  while ($sw.Elapsed.TotalSeconds -lt $Window) {
    $gpu += , ((& nvidia-smi --query-gpu=utilization.gpu,memory.used,clocks.sm,power.draw --format=csv,noheader,nounits) -split ',' | ForEach-Object { [double]::Parse($_.Trim(), [Globalization.CultureInfo]::InvariantCulture) })
    Start-Sleep -Milliseconds 400
  }
  $b = Get-Times; $ms = $sw.Elapsed.TotalMilliseconds
  $rows = foreach ($id in $b.Keys) { if ($a.ContainsKey($id)) { $d = $b[$id] - $a[$id]; if ($d -gt 0) { [pscustomobject]@{ Core = 100 * $d / $ms; Id = $id; Name = [T]::Name($id) } } } }
  $avg = 0..3 | ForEach-Object { $i = $_; ($gpu | ForEach-Object { $_[$i] } | Measure-Object -Average).Average }
  "t={0} cores={1:F2} gpu={2:F0}% vram={3:F0}MB clock={4:F0}MHz power={5:F1}W" -f $s, (($rows | Measure-Object Core -Sum).Sum / 100), $avg[0], $avg[1], $avg[2], $avg[3]
  $rows | Sort-Object Core -Descending | Select-Object -First $Top | ForEach-Object { '  {0,5:N1}%  {1,6}  {2}' -f $_.Core, $_.Id, $_.Name }
}
if ($Out) { New-Item -ItemType Directory -Force $Out | Out-Null; $report | Out-File -Encoding utf8 (Join-Path $Out 'profile.txt') }
$report
