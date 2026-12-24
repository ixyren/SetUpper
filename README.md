# SetUpper

Asistente de escritorio en **Rust** para Windows que organiza paso a paso los drivers, librerías y programas que sueles instalar tras formatear el sistema operativo.

## Características (v0.8.2)

- **Selección múltiple avanzada y botón flotante `SETUP`**: selecciona categorías completas (con estado indeterminado), grupos rápidos (**VC++ Redist** y **.NET / ASP.NET**), *tweaks* o *bloatware*. El botón dividido **`SETUP`** integra el guiñito (`ChevronUp` / `ChevronDown`) para desplegar y contraer con animación la lista scrolleable completa de seleccionados junto con el chip **Limpiar** en rojo pastel.
- **Animación fluida al expandir y contraer categorías** (apps y *Tweaks*) con opacidad y altura interpoladas (`ease_out_quint`).

- **Búsqueda en tiempo real y filtro por categorías** en la cabecera, con despliegue automático de coincidencias y popover para filtrar cualquier categoría o *Tweaks*.
- **Tweaks y optimización de Windows**: plan de energía *Alto rendimiento*, hibernación, tiempos de suspensión y apagado de pantalla (CA), aceleración del ratón, telemetría básica y desinstalación selectiva de 20 apps bloatware.
- **Todas las categorías contraídas al iniciar** para una vista limpia desde el primer segundo.
- **Interfaz sobria y cuadriculada** en tonos grafito/acero con esquinas rectas, filas separadas por líneas de 1 px, etiquetas con borde e indicador lateral minimalista (circulito gris pendiente / check verde completado).
- **Barra de estado en vivo** con fase (*Preparando*, *Descargando*, *Extrayendo*, *Instalando*), progreso, bytes y **velocidad real de descarga** (`MB/s`).
- **Iconos reales de cada aplicación con sombra** (embebidos con `rust-embed`), manteniendo iconos Lucide monocromáticos en las categorías.
- **Scroll smooth real a VSync nativo** (`window.on_next_frame`, 60/120/144+ Hz) sin saltos por bloques y scrollbar vertical sin recortes.
- **Fuente Google Sans** incrustada, **barra de título personalizada** en Rust, **pantalla animada de apertura (splash)** mientras analiza el sistema y **efectos de sonido sutiles** (*pop* al instalar y campanita al finalizar la cola).

- **Flujo guiado paso a paso** sin barra lateral ni distracciones: cada categoría muestra su descripción, progreso y botones de instalación directa.
- **Logo e icono propio** incrustado en la interfaz, el ejecutable y el instalador de Velopack.
- **Detección automática de GPU** con DXGI (`windows-rs`): muestra siempre los drivers oficiales de **NVIDIA** y **AMD**, colocando primero la tarjeta detectada con la insignia *Detectada en tu PC*.
- **Detección de programas ya instalados** mediante `winget export`, rutas locales (`detect_paths`) y registro `Uninstall` de Windows (`detect_display_name`), con **barra de carga e indicador animado** mientras se analiza el sistema.
- **Suite ArtCraft separada por programas**: instala únicamente las aplicaciones que necesites (`PhotoCraft`, `VectorCraft`, `DesignCraft`, `FigCraft`, `FilmCraft`, etc.).
- **Instalación silenciosa con `winget`**: individual, por paso (*Instalar paso*) o completa (*Instalar todo*) en cola secuencial sin consolas.
- **Autodescarga e instalación directa** para apps fuera de `winget` (**NVIDIA App** con `/s` + UAC y el último release x64 de **RustyFiles** con `--silent` desde GitHub).
- **Botón *Descargar*** para elementos sin instalador directo ni `winget` (como AMD Adrenalin), abriendo el enlace oficial en segundo plano sin bloquear ni cerrar la app.
- **Interfaz responsiva y animada** construida con **GPUI** (`gpui-kit 1.1`), iconos **Lucide** y animaciones nativas de entrada, despliegue, progreso y pulso del paso actual.
- **Catálogo editable con migración automática** en `%APPDATA%\SetUpper\catalog.json` y recarga en caliente con `notify`.
- **Actualizaciones automáticas** mediante **Velopack** desde GitHub Releases.

## Formato del catálogo (`catalog.json` v8)

Abre el archivo pulsando el icono de carpeta en la cabecera (o en `%APPDATA%\SetUpper\catalog.json`). Si aún tienes un catálogo anterior (v1–v7), SetUpper lo respalda automáticamente en `catalog.v<N>.bak.json` y actualiza al formato v8.

```json
{
  "version": 8,
  "steps": [
    {
      "id": "mi-paso",
      "title": "Nombre del paso",
      "description": "Qué incluye este paso y para qué sirve.",
      "items": [
        {
          "id": "mi-app",
          "name": "Mi App",
          "description": "Breve descripción del programa.",
          "repo_url": "https://github.com/autor/mi-app",
          "homepage": "https://mi-app.example",
          "winget_id": "Autor.MiApp",
          "download_url": null,
          "gpu_vendor": null,
          "installer": null,
          "detect_paths": ["%PROGRAMFILES%\\MiApp"],
          "detect_display_name": "Mi App",
          "confirm_message": null,
          "icon": "package",
          "accent_color": "#3B82F6",
          "open_source": true
        }
      ]
    }
  ]
}
```

- `winget_id`: instala mediante `winget`.
- `installer`: instalador directo opcional cuando no hay paquete en `winget`. Soporta dos modos:
  - `{ "kind": "nvidia_app", "page_url": "...", "fallback_url": "...", "silent_args": ["/s"] }` (elevado con UAC).
  - `{ "kind": "github_release", "repo": "owner/repo", "asset_suffix": "win-Setup.exe", "exclude_substrings": ["arm64"], "silent_args": ["--silent"], "elevate": false, "include_prereleases": false }`.
- `gpu_vendor`: opcional (`"nvidia"` o `"amd"`); ordena primero el driver correspondiente a la GPU detectada, muestra la insignia *Detectada en tu PC* y limita las instalaciones por lote a ese fabricante (ambos drivers siguen visibles para descarga manual).
- `confirm_message`: texto opcional que muestra un diálogo de advertencia (**Cancelar** / **Continuar e instalar**) antes de iniciar la instalación y excluye ese item de *Instalar paso* / *Instalar todo*.
- `open_source`: muestra el badge *Open source* cuando es `true`.

## Compilación y empaquetado

```powershell
# Regenerar assets/logo.ico y assets/logo-256.png desde assets/logo.svg
cargo run --example gen_icon

# Tests y desarrollo
cargo test
cargo run

# Release y paquete Velopack (win-x64)
cargo build --release
New-Item -ItemType Directory -Force target\pack-stage | Out-Null
Copy-Item target\release\setupper.exe target\pack-stage\setupper.exe
vpk pack --packId SetUpper --packVersion 0.2.0 --packDir target\pack-stage --mainExe setupper.exe --packTitle SetUpper --runtime win-x64 --icon assets\logo.ico --outputDir Releases
```

## Licencia

[MIT](LICENSE)
