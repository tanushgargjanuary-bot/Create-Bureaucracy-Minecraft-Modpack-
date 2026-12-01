@echo off
setlocal

rem OPTIONAL experimental Create: Bureaucracy server launcher (Windows).
rem Run from the Forge server root. Verify topology before using affinity.
set "SERVER_JAR=%SERVER_JAR%"
if not defined SERVER_JAR set "SERVER_JAR=forge-server.jar"

if not exist "%SERVER_JAR%" (
  echo ERROR: "%SERVER_JAR%" not found. Set SERVER_JAR to the installed Forge server jar.
  exit /b 1
)

rem Affinity mask 0A selects logical processors 1 and 3 (zero-based).
rem High priority is not real-time priority and does not pin OS interrupts.
start "" /High /affinity 0A java -Xms2G -Xmx9G -XX:MaxGCPauseMillis=35 -jar "%SERVER_JAR%" nogui %*
