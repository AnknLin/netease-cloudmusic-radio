@echo off
setlocal
set "EXE=C:\Program Files\NetEase\CloudMusic\cloudmusic.exe"
set "PS1=%~dp0enable_netease_smtc.ps1"
set "LOG=%~dp0netease_smtc.log"
echo [%date% %time%] start > "%LOG%"

tasklist /FI "IMAGENAME eq cloudmusic.exe" 2>nul | find /I "cloudmusic.exe" >nul
if not errorlevel 1 (
    taskkill /IM cloudmusic.exe /F >nul 2>&1
    timeout /t 2 /nobreak >nul
)

if not exist "%EXE%" (
    echo NetEase not found: %EXE% >> "%LOG%"
    exit /b 1
)

start "" "%EXE%" --remote-debugging-port=9222 -minimize
echo [%date% %time%] started exe >> "%LOG%"
timeout /t 12 /nobreak >nul
powershell -NoProfile -ExecutionPolicy Bypass -File "%PS1%" >> "%LOG%" 2>&1
echo [%date% %time%] powershell done error=%errorlevel% >> "%LOG%"
if /I not "%~1"=="/quiet" pause