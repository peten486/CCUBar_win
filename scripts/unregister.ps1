#Requires -Version 5.1
<#
.SYNOPSIS
    CCUBar Native Messaging Host 등록 해제 스크립트
#>
Set-StrictMode -Version Latest
$ErrorActionPreference = "Continue"

$NmName     = "xyz.peten.ccubar"
$ManifestOut = Join-Path $env:LOCALAPPDATA "CCUBar\nm_manifest.json"

# Chrome 레지스트리 키 제거
$ChromeKey = "HKCU:\SOFTWARE\Google\Chrome\NativeMessagingHosts\$NmName"
if (Test-Path $ChromeKey) {
    Remove-Item -Path $ChromeKey -Force
    Write-Host "Chrome 레지스트리 키 제거: $ChromeKey"
}

# Edge 레지스트리 키 제거
$EdgeKey = "HKCU:\SOFTWARE\Microsoft\Edge\NativeMessagingHosts\$NmName"
if (Test-Path $EdgeKey) {
    Remove-Item -Path $EdgeKey -Force
    Write-Host "Edge 레지스트리 키 제거: $EdgeKey"
}

# Manifest 파일 제거
if (Test-Path $ManifestOut) {
    Remove-Item -Path $ManifestOut -Force
    Write-Host "Manifest 파일 제거: $ManifestOut"
}

Write-Host ""
Write-Host "✔ Native Messaging Host 등록 해제 완료."
Write-Host "  브라우저를 재시작하세요."
