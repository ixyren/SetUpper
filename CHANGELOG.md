# Changelog

Todos los cambios notables de **SetUpper** se documentan en este archivo.
El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [0.2.0] - 2026-12-22

### Cambiado
- Catálogo reorganizado al formato **v2 por pasos** (`steps` / `items`) con un flujo guiado tipo *timeline*:
  1. Librerías Visual C++ (2005–2022, x86 y x64).
  2. DirectX End-User Runtime.
  3. Driver de tarjeta gráfica (NVIDIA App o AMD Adrenalin).
  4. Herramientas de desarrollo para Antigravity (Git, Node.js LTS + npm, Python 3.14, GitHub CLI, Antigravity).
  5. RustyFiles.
  6. ArtCraft.
  7. Navegador (Mozilla Firefox).
  8. Multimedia y utilidades (VLC, OBS Studio, Notepad++).
- Interfaz completamente rediseñada sin barra lateral ni panel de detalle: cabecera con progreso global, pasos desplegables con botón *Instalar paso* e *Instalar todo*, y barra de estado mínima.
- Eliminados del catálogo por defecto: PowerToys, 7-Zip, Rustup, Visual Studio Code y Windows Terminal.

### Añadido
- Nuevo logo de SetUpper (`assets/logo.svg`, `assets/logo.ico` y `assets/logo-256.png`), incrustado en el ejecutable, en la cabecera y en el instalador Velopack.
- Detección automática del fabricante de GPU mediante DXGI (`windows-rs`) para mostrar únicamente el driver correspondiente.
- Detección en segundo plano de programas ya instalados mediante `winget export`.
- Migración automática de catálogos antiguos (`v1`) guardando respaldo en `catalog.v1.bak.json`.
- Diseño responsivo para ventanas compactas (`< 760px`) y animaciones más fluidas (entrada escalonada, despliegue de pasos, barra de progreso animada y pulso sutil en el paso actual).

## [0.1.0] - 2026-12-22

### Añadido
- Aplicación de escritorio nativa en Rust para Windows construida con **GPUI** (`gpui-kit`), **Lucide Icons** (`gpui-kit-assets`), **Velopack**, **windows-rs** y **notify**.
- Interfaz sobria y moderna en modo oscuro con barra lateral de categorías, buscador en tiempo real, tarjetas responsivas con animaciones de entrada escalonadas, panel lateral de detalle deslizante y notificaciones integradas.
- Catálogo local editable en `%APPDATA%\SetUpper\catalog.json`, generado automáticamente la primera vez a partir de un catálogo de ejemplo con programas open-source (incluido RustyFiles, Git, VS Code, Rustup, Windows Terminal, PowerToys, 7-Zip, Notepad++, Firefox, VLC y OBS Studio).
- Recarga automática en caliente cuando `catalog.json` cambia en disco mediante `notify`.
- Instalación silenciosa individual y en cola secuencial mediante `winget` en segundo plano (sin ventana de consola), con estados por tarjeta (*En cola*, *Instalando*, *Instalado*, *Error*).
- Apertura de repositorios, páginas web oficiales y del archivo `catalog.json` usando `ShellExecuteW` de `windows-rs`.
- Comprobación e instalación automática de actualizaciones desde GitHub Releases mediante **Velopack**.
