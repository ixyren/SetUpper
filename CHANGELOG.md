# Changelog

Todos los cambios notables de **SetUpper** se documentan en este archivo.
El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [0.1.0] - 2026-12-22

### Añadido
- Aplicación de escritorio nativa en Rust para Windows construida con **GPUI** (`gpui-kit`), **Lucide Icons** (`gpui-kit-assets`), **Velopack**, **windows-rs** y **notify**.
- Interfaz sobria y moderna en modo oscuro con barra lateral de categorías, buscador en tiempo real, tarjetas responsivas con animaciones de entrada escalonadas, panel lateral de detalle deslizante y notificaciones integradas.
- Catálogo local editable en `%APPDATA%\SetUpper\catalog.json`, generado automáticamente la primera vez a partir de un catálogo de ejemplo con programas open-source (incluido RustyFiles, Git, VS Code, Rustup, Windows Terminal, PowerToys, 7-Zip, Notepad++, Firefox, VLC y OBS Studio).
- Recarga automática en caliente cuando `catalog.json` cambia en disco mediante `notify`.
- Instalación silenciosa individual y en cola secuencial mediante `winget` en segundo plano (sin ventana de consola), con estados por tarjeta (*En cola*, *Instalando*, *Instalado*, *Error*).
- Apertura de repositorios, páginas web oficiales y del archivo `catalog.json` usando `ShellExecuteW` de `windows-rs`.
- Comprobación e instalación automática de actualizaciones desde GitHub Releases mediante **Velopack**.
