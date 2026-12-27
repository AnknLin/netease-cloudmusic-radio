@echo off
setlocal
set "EXE=C:\Program Files\NetEase\CloudMusic\cloudmusic.exe"
set "PS1=%~dp0enable_netease_smtc.ps1"
set "LOG=%~dp0smtc_launcher.log"
echo [%date% %time%] start > "%LOG%"

echo ============================================================
echo  NetEase Cloud Music - start with Windows SMTC enabled
echo ============================================================
echo.
echo This will close a running NetEase Cloud Music and start it
echo with a local debug port, then enable its SMTC session.
echo Keep NetEase running while you play GTA6.
echo.

tasklist /FI "IMAGENAME eq cloudmusic.exe" 2>nul | find /I "cloudmusic.exe" >nul
if not errorlevel 1 (
    echo Closing the running NetEase...
    taskkill /IM cloudmusic.exe /F >nul 2>&1
    timeout /t 2 /nobreak >nul
)

if not exist "%EXE%" (
    echo NetEase not found: %EXE%
    pause
    exit /b 1
)

echo Starting NetEase...
start "" "%EXE%" --remote-debugging-port=9222 -minimize
echo [%date% %time%] started exe >> "%LOG%"
timeout /t 8 /nobreak >nul

echo Waiting for its debug port...
powershell -NoProfile -ExecutionPolicy Bypass -File "%PS1%" >> "%LOG%" 2>&1
echo [%date% %time%] powershell done error=%errorlevel% >> "%LOG%"
echo.
echo Done. Now start the game; the radio should see NetEase.
if /I not "%~1"=="/quiet" pause