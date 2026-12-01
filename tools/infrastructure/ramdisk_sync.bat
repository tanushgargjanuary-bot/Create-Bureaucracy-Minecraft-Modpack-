@echo off
setlocal

rem Create: Bureaucracy RAM-disk world mirror (Windows)
rem Run this from an elevated/appropriately permissioned account.
rem Override SOURCE_WORLD or BACKUP_WORLD before launching if required.
set "SOURCE_WORLD=%SOURCE_WORLD%"
if not defined SOURCE_WORLD set "SOURCE_WORLD=R:\world"
set "BACKUP_WORLD=%BACKUP_WORLD%"
if not defined BACKUP_WORLD set "BACKUP_WORLD=C:\bureaucracy_backup\world"

:sync
rem Refuse to mirror if the RAM disk is absent or this is not a Minecraft world.
if not exist "%SOURCE_WORLD%\level.dat" (
  echo [%DATE% %TIME%] ERROR: source world missing; refusing to touch backup: "%SOURCE_WORLD%"
  timeout /t 300 /nobreak >nul
  goto sync
)

if not exist "%BACKUP_WORLD%" mkdir "%BACKUP_WORLD%"
echo [%DATE% %TIME%] Syncing "%SOURCE_WORLD%" to "%BACKUP_WORLD%"...

rem /MIR mirrors deletions at the destination. The source guard above prevents
rem an absent/unmounted RAM disk from deleting the persistent backup.
robocopy "%SOURCE_WORLD%" "%BACKUP_WORLD%" /MIR /R:2 /W:5 /Z /FFT /COPY:DAT /DCOPY:DAT /XJ /NP
set "ROBOCOPY_RESULT=%ERRORLEVEL%"
if %ROBOCOPY_RESULT% GEQ 8 (
  echo [%DATE% %TIME%] ERROR: robocopy failed with exit code %ROBOCOPY_RESULT%.
) else (
  echo [%DATE% %TIME%] Sync complete; robocopy exit code %ROBOCOPY_RESULT%.
)

timeout /t 300 /nobreak >nul
goto sync
