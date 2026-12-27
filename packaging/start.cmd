@echo off
setlocal
cd /d "%~dp0"
set "ACCOTECH_UI=%~dp0dashboard"
set "ACCOTECH_DOCUMENT_WORKER=%~dp0worker\accotech-documents.exe"
set "DATA=%LOCALAPPDATA%\AccoTechLocal"
if not exist "%DATA%" mkdir "%DATA%"
set "ACCOTECH_DB=%DATA%\local.db"
if not exist "%ACCOTECH_DB%" (
  accotech.exe provision synthetic one 2026-03 INR > "%DATA%\credentials.json"
  if errorlevel 1 goto failed
)
echo Synthetic workspace. Load the private file %DATA%\credentials.json at sign-in.
echo Open http://127.0.0.1:7331 after the service starts. Press Ctrl+C to stop.
accotech.exe serve
:failed
pause
