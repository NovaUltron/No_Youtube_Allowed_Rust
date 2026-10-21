@echo off
:: Replace the path below with the absolute path to your main Rust project folder
set "PROJECT_DIR=C:\Users\hp\on"

:: Check if the executable exists in the parent folder and run it
if exist "%PROJECT_DIR%\your_program_name.exe" (
    cd /d "%PROJECT_DIR%"
    start "" "%PROJECT_DIR%\your_program_name.exe"
    exit
)

:: Error message if the file isn't found
echo Error: executable not found in %PROJECT_DIR%
pause
