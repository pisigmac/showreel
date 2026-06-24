@echo off
setlocal enabledelayedexpansion

echo Building Showreel Windows installer...

:: Check prerequisites
where cargo >nul 2>nul
if %errorlevel% neq 0 (
    echo Error: Rust/Cargo not found. Install from https://rustup.rs/
    exit /b 1
)

where wix >nul 2>nul
if %errorlevel% neq 0 (
    echo Error: WiX Toolset not found. Install from https://wixtoolset.org/
    exit /b 1
)

:: Build Rust binary
cd ..
cargo build --release --target x86_64-pc-windows-msvc
if %errorlevel% neq 0 (
    echo Error: Rust build failed
    exit /b 1
)

:: Build dashboard
cd dashboard
call npm install
if %errorlevel% neq 0 (
    echo Error: npm install failed
    exit /b 1
)
call npm run build
if %errorlevel% neq 0 (
    echo Error: Dashboard build failed
    exit /b 1
)
cd ..

:: Build WiX installer
cd wix
candle -arch x64 showreel.wxs
if %errorlevel% neq 0 (
    echo Error: WiX candle failed
    exit /b 1
)

light -ext WixUIExtension -ext WixUtilExtension -out Showreel-0.1.0-x64.msi showreel.wixobj
if %errorlevel% neq 0 (
    echo Error: WiX light failed
    exit /b 1
)

echo.
echo Build complete!
echo Installer: wix\Showreel-0.1.0-x64.msi
echo.

:: Optional: Sign the installer
if defined SIGNING_CERTIFICATE (
    echo Signing installer...
    signtool sign /f "%SIGNING_CERTIFICATE%" /p "%SIGNING_PASSWORD%" /tr http://timestamp.digicert.com /td sha256 /fd sha256 Showreel-0.1.0-x64.msi
    echo Installer signed.
)

cd ..
