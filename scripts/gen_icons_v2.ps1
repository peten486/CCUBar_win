Add-Type -AssemblyName System.Drawing

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Definition
$repoRoot  = Split-Path -Parent $scriptDir
$iconsDir  = Join-Path $repoRoot "extension\icons"
New-Item -ItemType Directory -Force -Path $iconsDir | Out-Null

function New-Icon([int]$sz, [string]$out) {
    $bmp = New-Object System.Drawing.Bitmap($sz, $sz, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g   = [System.Drawing.Graphics]::FromImage($bmp)

    $bgColor = [System.Drawing.Color]::FromArgb(220, 28, 28, 30)
    $g.Clear($bgColor)

    $pad    = [Math]::Max(2, [int]($sz / 10))
    $trackH = [Math]::Max(4, [int]($sz / 5))
    $trackY = [int](($sz - $trackH) / 2)
    $trackX = $pad
    $trackW = $sz - $pad * 2

    $trackBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(200, 60, 60, 65))
    $g.FillRectangle($trackBrush, $trackX, $trackY, $trackW, $trackH)
    $trackBrush.Dispose()

    $fillBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 56, 161, 105))
    $g.FillRectangle($fillBrush, $trackX, $trackY, [int]($trackW / 2), $trackH)
    $fillBrush.Dispose()

    $g.Dispose()
    $bmp.Save($out, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    Write-Host "OK: $out"
}

New-Icon 16  (Join-Path $iconsDir "icon16.png")
New-Icon 48  (Join-Path $iconsDir "icon48.png")
New-Icon 128 (Join-Path $iconsDir "icon128.png")
Write-Host "Done."
