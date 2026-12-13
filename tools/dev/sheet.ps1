# sheet.ps1 <folder> : joins the t*.png screenshots of a smoke run into sheet.png
param([string]$Dir, [int]$Cols = 4, [int]$W = 480)
Add-Type -AssemblyName System.Drawing
$f = @(Get-ChildItem $Dir -Filter 't*.png' | Sort-Object Name); $H = [int]($W * 9 / 16)
$rows = [math]::Ceiling($f.Count / $Cols); $b = New-Object Drawing.Bitmap ($W * $Cols), ($H * $rows)
$g = [Drawing.Graphics]::FromImage($b); $font = New-Object Drawing.Font 'Consolas', 14; $i = 0
foreach ($x in $f) {
  $im = [Drawing.Image]::FromFile($x.FullName); $cx = ($i % $Cols) * $W; $cy = [math]::Floor($i / $Cols) * $H
  $g.DrawImage($im, $cx, $cy, $W - 2, $H - 2); $g.DrawString($x.BaseName, $font, [Drawing.Brushes]::Lime, $cx + 4, $cy + 4); $im.Dispose(); $i++
}
$b.Save((Join-Path (Resolve-Path $Dir) 'sheet.png')); $g.Dispose(); $b.Dispose()
