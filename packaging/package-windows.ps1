# Windows x64: builds the release program, stages it with the pictures, makes a zip and,
# when Inno Setup (iscc) is installed, a Setup.exe. Output: target\installers
param(
    [string]$Version = "0.2.0-alpha",
    [string]$CartoonsDir = $env:CARTOONS_DIR
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

cargo build --release -p open-eqms-desktop
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

$out = Join-Path $root "target\installers"
$name = "Open-EQMS-$Version-windows-x64"
$stage = Join-Path $out $name
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force $stage | Out-Null

Copy-Item "target\release\open-eqms-desktop.exe" $stage
Copy-Item "LICENSE", "NOTICE", "THIRD_PARTY_NOTICES.md", "docs\USER_GUIDE.md" $stage
(Get-Content "packaging\README-install.txt" -Raw).Replace("@VERSION@", $Version) |
    Set-Content (Join-Path $stage "README.txt") -Encoding utf8

if ($CartoonsDir -and (Test-Path $CartoonsDir)) {
    $pictures = Join-Path $stage "cartoons"
    New-Item -ItemType Directory -Force $pictures | Out-Null
    Copy-Item (Join-Path $CartoonsDir "*.png") $pictures
    Write-Host "Pictures: $((Get-ChildItem $pictures -Filter *.png).Count)"
} elseif ($env:REQUIRE_CARTOONS -eq "1") {
    throw "REQUIRE_CARTOONS=1 but CARTOONS_DIR is missing"
} else {
    Write-Warning "No picture pack (CARTOONS_DIR): building without cartoons."
}

$zip = Join-Path $out "Dromation-$name.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip
Write-Host "Zip: $zip"

$iscc = Get-Command iscc -ErrorAction SilentlyContinue
if (-not $iscc) {
    $known = "C:\Program Files (x86)\Inno Setup 6\ISCC.exe"
    if (Test-Path $known) { $iscc = Get-Item $known }
}
if ($iscc) {
    $path = if ($iscc.Source) { $iscc.Source } else { $iscc.FullName }
    & $path "/DAppVersion=$Version" "/DStageDir=$stage" "/DOutputDir=$out" "/DOutputName=Dromation-Open-EQMS-$Version-windows-x64-setup" "packaging\windows\open-eqms.iss"
    if ($LASTEXITCODE -ne 0) { throw "iscc failed" }
    Write-Host "Installer: $out\Dromation-Open-EQMS-$Version-windows-x64-setup.exe"
} else {
    Write-Warning "Inno Setup (iscc) not found: only the zip was made."
}

if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
@(Get-ChildItem $out -File | Where-Object { $_.Name -notlike "SHA256*" }) | Get-FileHash -Algorithm SHA256 |
    ForEach-Object { "$($_.Hash.ToLower())  $(Split-Path -Leaf $_.Path)" } |
    Set-Content (Join-Path $out "SHA256-windows.txt") -Encoding ascii
