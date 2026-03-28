@echo off
title 🌌 Orbe de Verix - Senado de Sueños
color 0B
echo.
echo ==============================================================
echo   Iniciando el Modulo de Subconsciente (Rust Engine)
echo   Verix evaluara los datos del Batallon de forma democratica
echo ==============================================================
echo.

cd /d "%~dp0"
if exist "verix_suenos\target\release\verix_suenos.exe" (
    verix_suenos\target\release\verix_suenos.exe
) else (
    echo [ERROR] No encuentro el binario compilado.
    echo Asegurate de que Verix termino de ejecutar "cargo build --release".
    pause
)
