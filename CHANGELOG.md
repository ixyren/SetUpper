# Changelog

Todos los cambios notables de **SetUpper** se documentan en este archivo.
El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [0.8.4] - 2026-12-24

### Añadido
- **Tweak «Desactivar Windows Defender» (protección en tiempo real):** desactiva la protección en tiempo real mediante la directiva `DisableRealtimeMonitoring` y `Set-MpPreference` (requiere UAC), dejándolo listo para ejecutar **DefenderRemover** sin interferencias. Con estado detectado en el registro, badge de estado y botón de reactivación.
- **Defender Remover** en el catálogo de programas (`catalog.json`, categoría *Seguridad y control del sistema*): descarga desde GitHub Releases (`ionuttbara/windows-defender-remover`) con selección de versión y aviso de confirmación antes de instalar.

## [0.8.3] - 2026-12-24

### Mejorado
- **Ventana de seleccionados con fondo oscuro sólido y borde definido**, padding y sombra propia para destacar limpiamente sobre el catálogo.
- **Scroll smooth real a VSync** dentro de la lista de seleccionados (`window.on_next_frame` con amortiguación exponencial), sin propagar la rueda al scroll principal.

## [0.8.2] - 2026-12-24

### Mejorado
- **Ventana flotante de seleccionados scrolleable:** muestra *todos* los elementos seleccionados (sin límite de 6) dentro de un área con scroll propio (`max_h: 240 px`, barra vertical) sin afectar el scroll del catálogo principal, manteniendo el chip rojo pastel **Limpiar** fijo debajo.
- **Botón `SETUP` dividido con guiñito integrado:** se elimina la barra superior `Seleccionados (N)`; la parte izquierda ejecuta **`SETUP`** y el guiñito derecho (`ChevronUp` / `ChevronDown`) despliega y contrae la lista hacia arriba con animación suave (`ease_in_out` / `ease_out_quint`, `260 ms`).

## [0.8.1] - 2026-12-24

### Mejorado
- **Selección masiva por categoría y por paquete:** casilla en la cabecera de cada categoría (incluyendo *Tweaks*) con estado indeterminado cuando hay selección parcial, y botones de selección rápida **VC++ Redist (12)** y **.NET / ASP.NET (6)** dentro de *Librerías base*.
- **Dock flotante `SETUP →` uniforme y plegable:** los chips seleccionados, el botón **Limpiar** y el botón **`SETUP →`** comparten ahora exactamente el mismo ancho (`270 px`).
- **Botón *Limpiar* estilo chip en rojo pastel** con icono de limpieza (`BrushCleaning`) dentro de la pila superior.
- **Lista de seleccionados desplegable y contraíble con animación** mediante la barra `Seleccionados (N)` encima de `SETUP →`.

## [0.8.0] - 2026-12-24

### Añadido
- **Botón flotante animado `SETUP →`** en la esquina inferior derecha: al marcar programas, *tweaks* o apps *bloatware* con sus casillas, va apilando encima cada elemento seleccionado con animación individual de entrada (botón `×` para quitar cada chip y botón *Limpiar*). Al pulsar **`SETUP →`**, encola todas las apps instalables, abre las páginas de descarga manual y aplica los tweaks/bloatware seleccionados en lote con notificación resumen y campanita final.
- **Animación al contraer y desplegar categorías:** tanto los pasos del catálogo como el apartado *Tweaks* animan suavemente su altura y opacidad (`ease_out_quint`, `220 ms` al contraer / `260 ms` al expandir) con control de época para evitar cortes si se pulsan rápido.

## [0.7.0] - 2026-12-24

### Añadido
- **Barra de búsqueda en tiempo real y filtro por categorías** en la cabecera: filtra al instante mientras escribes programas, descripciones, `winget_id`, categorías y opciones de *Tweaks*, desplegando automáticamente las coincidencias e incluyendo un botón popover para seleccionar o limpiar la categoría.
- **Apartado «Tweaks y optimización de Windows»** con estética cuadriculada:
  - Plan de energía **Alto rendimiento** (con botón para volver a *Equilibrado*).
  - **Hibernación** (`powercfg /h off` / `on` con UAC).
  - **Suspensión y apagado de pantalla (CA)** con selectores rápidos (`Nunca`, `10`, `15`, `30`, `60`, `120 min`).
  - **Aceleración del ratón** con aplicación inmediata vía `SystemParametersInfoW`.
  - **Telemetría básica** (`AllowTelemetry`, `DisabledByGroupPolicy`, `DiagTrack` y `dmwappushservice` con UAC).
  - **Desinstalador selectivo de apps bloatware** con lista de 20 paquetes Appx preinstalados, detección de estado (*Instalada* / *Eliminada*), casillas individuales y confirmación antes de desinstalar.
- **Nuevos programas en catálogo v8**: **Microsoft Edge WebView2 Runtime**, **7-Zip**, **Intel Wireless Wi-Fi Drivers**, **Intel Wireless Bluetooth Drivers** y **DaVinci Resolve Studio**, con sus respectivos iconos PNG embebidos.

### Corregido
- **Scroll smooth real a VSync nativo:** movido el listener `on_scroll` al hijo directo a pantalla completa dentro de `main-scroll` para interceptar el evento `Bubble` *antes* del listener interno de GPUI que causaba saltos por bloques.
- **Categorías contraídas al abrir:** todas las secciones (incluida *Tweaks*) inician cerradas hasta que el usuario las despliega, busca o filtra por categoría.

## [0.6.0] - 2026-12-24

### Cambiado
- **Indicador izquierdo simplificado:** se sustituyen los números del riel por un circulito gris discreto cuando faltan apps por instalar en la categoría (manteniendo el check verde al completarse).
- **Drivers de AMD siempre visibles:** en *Drivers y periféricos* ahora se muestran siempre tanto **NVIDIA App** como **AMD Software: Adrenalin Edition**, ordenando primero la GPU detectada en el equipo y conservando la insignia *Detectada en tu PC* y la seguridad en instalaciones por lote.
- **Rediseño visual sobrio y cuadriculado:** nueva paleta oscura neutra grafito/acero, tarjetas y filas rectangulares en cuadrícula con divisores de 1 px, etiquetas con borde recto, marcos cuadrados para los iconos (conservando las sombras y los PNG reales), splash con marco arquitectónico y barras de progreso planas sin degradado violeta.

## [0.5.0] - 2026-12-24

### Añadido
- **Barra de estado en vivo** (38 px) mostrando la fase actual (*Preparando*, *Descargando*, *Extrayendo*, *Instalando*), el programa, barra de progreso, porcentaje, MB descargados/totales, **velocidad de descarga en tiempo real** (`MB/s` / `KB/s`) y elementos restantes en cola — tanto para descargas directas (`ureq` en bloques de 64 KB con velocidad suavizada EMA) como para `winget` (lectura en streaming de `stdout`).
- **Iconos reales de cada aplicación** (54 PNG de 64×64 incrustados con `rust-embed` en `assets/app_icons/`) presentados en insignias redondeadas con **sombra real (`BoxShadow`)**, manteniendo los iconos Lucide en las cabeceras de categoría.

### Corregido
- **Scroll fluido a VSync nativo y scrollbar arreglada:** el suavizado ahora usa `window.on_next_frame` con amortiguación exponencial independiente de la tasa de refresco (60/120/144/240 Hz), la scrollbar vertical se separa del contenedor de scroll como hermano para evitar recortes, y se elimina el halo animado infinito en reposo para máxima fluidez.
- **VoiceGen (y demás apps solo-descarga ya instaladas):** cuando ya están detectadas en el sistema muestran un botón sutil **Instalado** con check en lugar del botón azul primario **Descargar**.

## [0.4.0] - 2026-12-24

### Añadido
- **Fuente `Google Sans`** (variable OFL) incrustada y aplicada en toda la aplicación.
- **Barra de título personalizada en Rust** (`TitleBar` de `gpui-component`) sin la barra nativa de Windows, con logo, versión y botón para activar/silenciar los sonidos.
- **Pantalla animada de apertura (splash)** que realiza la detección de GPU, paquetes `winget` y registro `Uninstall` en segundo plano antes de revelar la lista principal con transición suave.
- **Scroll suave** interpolado con rueda del ratón (`ScrollHandle`) y transiciones de despliegue/hover más fluidas.
- **Efectos de sonido sutiles** sintetizados en memoria (`src/sound.rs` vía `PlaySoundW`): *pop* al pulsar instalar y campanita suave al finalizar la cola.
- **Iconos y colores personalizados por aplicación** (`icon` y `accent_color` en `catalog.json`).
- Nuevas aplicaciones: **Argus**, **Logitech G HUB**, **ATK HUB**, **.NET Desktop Runtime (8/9/10)**, **ASP.NET Core Runtime (8/9/10)**, **Bitwarden**, **Quick Share de Google**, **IM-Magic Partition Resizer Free**, **IObit Unlocker**, **Archetype**, **SuperDuperF4**, **Telegram Desktop**, **qBittorrent**, **Nickvision Parabolic**, **Steam**, **Epic Games Launcher (Beta en Rust)**, **Rockstar Games Launcher**, **Namida** y **Shutter Encoder**.

### Cambiado
- **Catálogo reorganizado a v7** en 9 categorías claras: *Librerías base del sistema*, *Drivers y periféricos*, *Desarrollo y Antigravity*, *Sistema y utilidades esenciales*, *Tus aplicaciones (iXyren)* (con **Supp** movida aquí), *Navegador, comunicación y descargas*, *Juegos y launchers*, *Multimedia, audio, vídeo e IA* y *Suite ArtCraft*.
- Detección por `DisplayName` mejorada para reconocer nombres con versión pegada o separada por espacio (p. ej. `ATK HUB3.2.16`, `Upscayl 2.15.0`, `Nickvision Parabolic 2026.5.0`).

## [0.3.0] - 2026-12-24

### Añadido
- Soporte de `include_prereleases` en instaladores de tipo `github_release` para proyectos que publican builds *nightly*/prerelease.
- Nuevo paso **Tus aplicaciones (ixyren)** con **UpScreen**, **ClipGen Studio**, **DisplayFixed** y **VoiceGen**.
- Añadidos **Serein** (cliente nativo de Discord en Rust, conectado a sus releases *nightly*) y **Supp** en el paso **Navegador y comunicación**.
- Añadido **UpScayl** (`Upscayl.Upscayl`) al paso **Multimedia y utilidades**.
- Catálogo actualizado a **v6** (respalda automáticamente el anterior en `catalog.v5.bak.json`).

## [0.2.4] - 2026-12-22

### Añadido
- Nuevo campo opcional `confirm_message` en `catalog.json`: muestra un diálogo modal de advertencia con botones **Cancelar** y **Continuar e instalar** antes de iniciar la instalación del programa.
- Los programas con `confirm_message` muestran un icono de advertencia en el botón **Instalar** y se omiten de las instalaciones por lotes (*Instalar paso* / *Instalar todo*) para garantizar la confirmación manual.

## [0.2.3] - 2026-12-22

### Añadido
- **K-Lite Codec Pack Mega (con Media Player Classic)** (`CodecGuide.K-LiteCodecPack.Mega`) en el paso *Multimedia y utilidades*, con detección local por `mpc-hc64.exe` y carpeta de instalación.
- Catálogo actualizado a **v5** (respalda automáticamente el anterior en `catalog.v4.bak.json`).

## [0.2.2] - 2026-12-22

### Añadido
- Paso **Suite ArtCraft (programas individuales)** con sus 18 aplicaciones separadas (`ArtCraft`, `ArtCraft Launcher`, `PhotoCraft`, `VectorCraft`, `DesignCraft`, `FilmCraft`, `EffectCraft`, `LightCraft`, `SoundCraft`, `PdfCraft`, `GridCraft`, `DeckCraft`, `WordCraft`, `FigCraft`, `CADCraft`, `MaterialCraft`, `TextureCraft` y `Craft Anything`) para instalar solo las que uses.
- Indicador y **barra de carga indeterminada animada** en la cabecera y barra de estado mientras SetUpper analiza el sistema al iniciar o recargar el catálogo.
- Nuevos campos opcionales en el catálogo v4: `detect_paths` y `detect_display_name`.

### Corregido
- Detección de programas ya instalados mejorada: además de `winget export`, ahora comprueba rutas locales (`detect_paths` con expansión de `%LOCALAPPDATA%`, `%PROGRAMFILES%`, etc.) y las claves `Uninstall` del registro de Windows (`HKCU`, `HKLM` y `WOW6432Node`) evitando falsos positivos como *ArtCraft* vs *ArtCraft Launcher*.

## [0.2.1] - 2026-12-22

### Corregido
- Crash (`0xc0000409`) al pulsar **Descargar**, **Abrir repositorio** o **Abrir catálogo**: `ShellExecuteW` ahora se ejecuta siempre en un hilo de fondo en lugar del hilo de UI de GPUI, evitando la reentrada en el `WndProc`. Los errores al abrir enlaces se muestran como notificación.

### Añadido
- Nuevo módulo de autodescarga e instalación directa (`src/downloader.rs`) usando `ureq` y ejecución elevada con espera (`ShellExecuteExW` + `WaitForSingleObject`).
- **NVIDIA App** conectado al instalador oficial x64 (resuelto dinámicamente desde la página de NVIDIA con URL de respaldo) e instalación desatendida con `/s` (con UAC) que autodetecta la GPU instalada.
- **RustyFiles** conectado a los releases de `gelenmedya/rustyfiles` en GitHub: descarga automáticamente el último instalador `win-Setup.exe` (x64) y lo instala silenciosamente con `--silent` sin UAC.
- Detección local de instalaciones directas de **NVIDIA App** y **RustyFiles** al arrancar y al recargar el catálogo.
- Catálogo actualizado a **v3** (respalda automáticamente el anterior en `catalog.v2.bak.json`).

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
