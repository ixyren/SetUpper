# SetUpper

Asistente de escritorio en **Rust** para Windows que organiza paso a paso los drivers, librerías y programas que sueles instalar tras formatear el sistema operativo.

## Características (v0.2.0)

- **Flujo guiado paso a paso (timeline)** sin barra lateral ni distracciones: cada paso muestra su descripción, progreso y botones de instalación directa.
- **Logo e icono propio** incrustado en la interfaz, el ejecutable y el instalador de Velopack.
- **Detección automática de GPU** con DXGI (`windows-rs`): muestra el driver oficial correspondiente a tu tarjeta (NVIDIA o AMD; ambos si no se detecta).
- **Detección de programas ya instalados** mediante `winget export` en segundo plano.
- **Instalación silenciosa con `winget`**: individual, por paso (*Instalar paso*) o completa (*Instalar todo*) en cola secuencial sin consolas.
- **Botón *Descargar*** para elementos sin paquete oficial en `winget` (como NVIDIA App, AMD Adrenalin o RustyFiles).
- **Interfaz responsiva y animada** construida con **GPUI** (`gpui-kit 1.1`), iconos **Lucide** y animaciones nativas de entrada, despliegue, progreso y pulso del paso actual.
- **Catálogo editable con migración automática** en `%APPDATA%\SetUpper\catalog.json` y recarga en caliente con `notify`.
- **Actualizaciones automáticas** mediante **Velopack** desde GitHub Releases.

## Formato del catálogo (`catalog.json` v2)

Abre el archivo pulsando el icono de carpeta en la cabecera (o en `%APPDATA%\SetUpper\catalog.json`). Si aún tienes un catálogo v1, SetUpper lo respalda automáticamente en `catalog.v1.bak.json` y actualiza al formato v2.

```json
{
  "version": 2,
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
          "open_source": true
        }
      ]
    }
  ]
}
```

- `winget_id`: si es `null`, la acción principal pasa a ser **Descargar** y abre `download_url` (o `homepage` / `repo_url`).
- `gpu_vendor`: opcional (`"nvidia"` o `"amd"`); oculta el item si tu GPU es del otro fabricante.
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
