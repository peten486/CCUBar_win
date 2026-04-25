#Requires -Version 5.1
# CCUBar 아이콘 PNG 생성 (System.Drawing 사용)
# PowerShell에서 System.Drawing으로 진행바 아이콘 생성

Add-Type -AssemblyName System.Drawing

$script_dir = Split-Path -Parent $MyInvocation.MyCommand.Definition
$repo_root  = Split-Path -Parent $script_dir
$icons_dir  = Join-Path $repo_root "extension\icons"
New-Item -ItemType Directory -Force -Path $icons_dir | Out-Null

function New-CCUBarIcon {
    param([int]$Size, [string]$OutputPath)

    $bmp = New-Object System.Drawing.Bitmap($Size, $Size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g   = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias

    # 배경: 다크 반투명 (ARGB 4-arg overload via reflection workaround)
    $bg = [System.Drawing.Color]::FromArgb([int][uint32]0xDC1C1C1E)
    $g.Clear($bg)

    # 외곽 테두리
    $borderColor = [System.Drawing.Color]::FromArgb([int][uint32]0xC8B4B4B9)
    $borderPen   = New-Object System.Drawing.Pen($borderColor, 1)
    $g.DrawRectangle($borderPen, 0, 0, $Size - 1, $Size - 1)

    # 진행바 트랙
    $pad    = [Math]::Max(2, [int]($Size / 10))
    $trackH = [Math]::Max(4, [int]($Size / 4))
    $trackY = [int](($Size - $trackH) / 2)
    $trackX = $pad
    $trackW = $Size - $pad * 2

    $trackBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb([int][uint32]0xC83C3C41))
    $g.FillRectangle($trackBrush, $trackX, $trackY, $trackW, $trackH)

    # 진행바 채움 (50% 녹색 — 정적 대표 상태)
    $fillW  = [int]($trackW / 2)
    $fillColor = [System.Drawing.Color]::FromArgb([int][uint32]0xFF38A169)
    $fillBrush = New-Object System.Drawing.SolidBrush($fillColor)
    $g.FillRectangle($fillBrush, $trackX, $trackY, $fillW, $trackH)

    # 저장
    $bmp.Save($OutputPath, [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose()
    $bmp.Dispose()
    Write-Host "생성: $OutputPath ($Size x $Size)"
}

New-CCUBarIcon -Size 16  -OutputPath (Join-Path $icons_dir "icon16.png")
New-CCUBarIcon -Size 48  -OutputPath (Join-Path $icons_dir "icon48.png")
New-CCUBarIcon -Size 128 -OutputPath (Join-Path $icons_dir "icon128.png")

Write-Host "아이콘 생성 완료."
