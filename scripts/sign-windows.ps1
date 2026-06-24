# Showreel Windows Code Signing Script
# Requires: Windows SDK (signtool.exe), code signing certificate

param(
    [Parameter(Mandatory=$true)]
    [string]$CertificatePath,
    
    [Parameter(Mandatory=$true)]
    [string]$CertificatePassword,
    
    [string]$TimestampUrl = "http://timestamp.digicert.com",
    
    [string]$InstallerPath = "wix\Showreel-0.1.0-x64.msi",
    
    [string]$ExecutablePath = "target\release\showreel.exe"
)

# Find signtool
$signTool = Get-ChildItem -Path "C:\Program Files (x86)\Windows Kits" -Recurse -Filter "signtool.exe" | Select-Object -First 1
if (-not $signTool) {
    $signTool = Get-ChildItem -Path "C:\Program Files\Windows Kits" -Recurse -Filter "signtool.exe" | Select-Object -First 1
}

if (-not $signTool) {
    Write-Error "signtool.exe not found. Install Windows SDK."
    exit 1
}

Write-Host "Found signtool: $($signTool.FullName)"

# Sign executable
if (Test-Path $ExecutablePath) {
    Write-Host "Signing executable..."
    & $signTool.FullName sign `
        /f $CertificatePath `
        /p $CertificatePassword `
        /tr $TimestampUrl `
        /td sha256 `
        /fd sha256 `
        /a `
        $ExecutablePath
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "Executable signed successfully."
    } else {
        Write-Error "Failed to sign executable."
    }
}

# Sign installer
if (Test-Path $InstallerPath) {
    Write-Host "Signing installer..."
    & $signTool.FullName sign `
        /f $CertificatePath `
        /p $CertificatePassword `
        /tr $TimestampUrl `
        /td sha256 `
        /fd sha256 `
        /a `
        $InstallerPath
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "Installer signed successfully."
    } else {
        Write-Error "Failed to sign installer."
    }
}

Write-Host "Done."
