@echo off
setlocal EnableDelayedExpansion
cd %~dp0


where cargo-binstall >nul 2>nul
if %ERRORLEVEL% neq 0 (
    echo Installing 'cargo-binstall'...
    cmd /c "powershell -ExecutionPolicy Unrestricted -Command ""Import-Module Microsoft.PowerShell.Utility; Invoke-Expression (Invoke-WebRequest 'https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.ps1').Content"""
    echo.
)


if exist java-spaghetti-gen.exe (
    set /p ansJSGen="Reinstall 'java-spaghetti-gen'?  [y/N]: "
    if /i "!ansJSGen!" == "y" goto UninstallJSGen
    goto SkipInstallJSGen
    :UninstallJSGen
    echo Deleting previous 'java-spaghetti-gen' executable...
    del /q /f java-spaghetti-gen.exe >nul 2>nul
)
echo Installing 'java-spaghetti-gen'...
echo   - Cloning 'Dirbaio/java-spaghetti'...
@REM rmdir /s /q java-spaghetti >nul 2>nul
@REM git clone https://github.com/Dirbaio/java-spaghetti -n >nul 2>nul
echo   - Checking out commit 'cef9ce16773133fe3c44843b72717d4b678e9f6f'...
pushd java-spaghetti
@REM git checkout cef9ce16773133fe3c44843b72717d4b678e9f6f >nul 2>nul
popd
echo   - Building 'java-spaghetti-gen'...
pushd java-spaghetti\java-spaghetti-gen
cargo build
popd
echo   - Moving built executable to '.\scripts'...
copy /y java-spaghetti\target\debug\java-spaghetti-gen.exe java-spaghetti-gen.exe >nul 2>nul
echo   - Removing leftovers...
pushd java-spaghetti
@REM cargo clean --quiet
popd
@REM rmdir /s /q java-spaghetti >nul 2>nul
echo.
:SkipInstallJSGen


where form >nul 2>nul
if %ERRORLEVEL% equ 0 (
    set /p _ansForm="Reinstall 'form'?  [y/N]: "
    if /i "!_ansForm!" == "y" goto UninstallForm
    goto SkipInstallForm
    :UninstallForm
    echo Uninstalling 'form'...
    cargo uninstall form
)
echo Installing 'form'
cargo binstall -y form
:SkipInstallForm

echo Done!
