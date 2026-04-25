#Requires -Version 5.1
<#
.SYNOPSIS
    CCUBar Native Messaging Host 등록 스크립트

.DESCRIPTION
    ccubar_nmhost.exe를 Chrome/Edge Native Messaging Host로 등록합니다.
    관리자 권한 불필요 (HKCU 스코프).

.PARAMETER ChromeExtId
    Chrome 확장 ID (chrome://extensions 에서 확인)

.PARAMETER EdgeExtId
    Edge 확장 ID (edge://extensions 에서 확인). 생략 시 Chrome만 등록.

.PARAMETER HostExePath
    ccubar_nmhost.exe 절대 경로. 기본값: 스크립트 상위 폴더\nmhost\target\release\ccubar_nmhost.exe

.EXAMPLE
    .\register.ps1 -ChromeExtId "abcdef..." -EdgeExtId "ghijkl..."
#>
param(
    [Parameter(Mandatory = $true)]
    [string]$ChromeExtId,

    [string]$EdgeExtId = "",

    [string]$HostExePath = ""
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

# ---- 경로 결정 ----
$ScriptDir   = Split-Path -Parent $MyInvocation.MyCommand.Definition
$RepoRoot    = Split-Path -Parent $ScriptDir
$TemplateFile = Join-Path $RepoRoot "nmhost\manifest.template.json"

if (-not $HostExePath) {
    $HostExePath = Join-Path $RepoRoot "nmhost\target\release\ccubar_nmhost.exe"
}

if (-not (Test-Path $HostExePath)) {
    Write-Error "ccubar_nmhost.exe 를 찾을 수 없습니다: $HostExePath`n먼저 'cargo build --release' 를 실행하세요."
    exit 1
}
if (-not (Test-Path $TemplateFile)) {
    Write-Error "manifest.template.json 을 찾을 수 없습니다: $TemplateFile"
    exit 1
}

# ---- manifest 생성 ----
$InstallDir  = Join-Path $env:LOCALAPPDATA "CCUBar"
$null = New-Item -ItemType Directory -Force -Path $InstallDir
$ManifestOut = Join-Path $InstallDir "nm_manifest.json"

$HostPathEscaped = ($HostExePath -replace '\\', '\\')
$Content = Get-Content $TemplateFile -Raw -Encoding UTF8
$Content = $Content -replace '__HOST_PATH__',    $HostPathEscaped
$Content = $Content -replace '__CHROME_EXT_ID__', $ChromeExtId
$Content = $Content -replace '__EDGE_EXT_ID__',   $(if ($EdgeExtId) { $EdgeExtId } else { "PLACEHOLDER_EDGE_ID" })

# BOM 없는 UTF-8
[IO.File]::WriteAllText($ManifestOut, $Content, [Text.UTF8Encoding]::new($false))
Write-Host "Manifest 생성: $ManifestOut"

# ---- 레지스트리 등록 ----
$NmName = "xyz.peten.ccubar"

# Chrome
$ChromeKey = "HKCU:\SOFTWARE\Google\Chrome\NativeMessagingHosts\$NmName"
$null = New-Item -Path $ChromeKey -Force
Set-ItemProperty -Path $ChromeKey -Name "(default)" -Value $ManifestOut
Write-Host "Chrome 등록 완료: $ChromeKey"

# Edge
if ($EdgeExtId) {
    $EdgeKey = "HKCU:\SOFTWARE\Microsoft\Edge\NativeMessagingHosts\$NmName"
    $null = New-Item -Path $EdgeKey -Force
    Set-ItemProperty -Path $EdgeKey -Name "(default)" -Value $ManifestOut
    Write-Host "Edge 등록 완료: $EdgeKey"
}

Write-Host ""
Write-Host "✔ Native Messaging Host 등록 완료!"
Write-Host "  브라우저를 완전히 종료 후 재시작하세요."
Write-Host "  확장을 아직 로드하지 않았다면 chrome://extensions (또는 edge://extensions) 에서"
Write-Host "  '압축 해제된 확장 프로그램 로드' → extension/ 폴더를 선택하세요."
