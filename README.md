# SetUpper

Catálogo de escritorio en **Rust** para Windows que reúne los repositorios y paquetes de los programas que sueles instalar tras formatear el sistema operativo.

## Características (v0.1.0)

- **Interfaz nativa con GPU** construida con **GPUI** (`gpui-kit 1.1`), estilo oscuro sobrio y moderno, iconos **Lucide** y animaciones fluidas de entrada/detalle.
- **Catálogo editable** almacenado en `%APPDATA%\SetUpper\catalog.json` (se crea automáticamente al primer inicio).
- **Recarga en caliente** con `notify`: al editar y guardar `catalog.json`, la lista se actualiza al instante.
- **Instalación silenciosa con `winget`**: individual o por lotes (cola secuencial en segundo plano), sin abrir consolas.
- **Solo repositorio**: si una aplicación aún no tiene paquete en `winget` (por ejemplo, RustyFiles), el botón queda marcado como *Solo repositorio* para abrir su repo directamente.
- **Integración nativa con Windows** mediante `windows-rs` (`ShellExecuteW`) para abrir enlaces y el archivo de catálogo.
- **Actualizaciones automáticas** mediante **Velopack** conectadas a los releases de este repositorio.

## Cómo personalizar tu catálogo

Abre el archivo pulsando **Abrir catálogo** en la barra lateral (o navega a `%APPDATA%\SetUpper\catalog.json`). Cada entrada sigue este formato:

```json
{
  "version": 1,
  "programs": [
    {
      "id": "mi-programa",
      "name": "Mi Programa",
      "description": "Breve descripción del programa.",
      "category": "Utilidades",
      "repo_url": "https://github.com/usuario/mi-programa",
      "homepage": "https://mi-programa.example",
      "winget_id": "Autor.MiPrograma",
      "tags": ["cli", "productividad"],
      "open_source": true
    }
  ]
}
```

- `winget_id`: opcional (`null` si solo quieres tener el repositorio a mano).
- `homepage`: opcional (`null` si no aplica).
- Categorías con icono asignado: `Desarrollo`, `Utilidades`, `Archivos`, `Multimedia`, `Internet`, `Sistema` (cualquier otra usa el icono genérico de paquete).
- Si el JSON contiene algún error de sintaxis, SetUpper no se cierra: muestra un aviso y carga temporalmente el catálogo por defecto.

## Compilación en local

Requisitos: Rust (toolchain MSVC), `.NET SDK` (solo para empaquetar con `vpk`) y `winget` en Windows.

```powershell
# Desarrollo
cargo run

# Tests unitarios
cargo test

# Release
cargo build --release
```

## Flujo de versiones y publicación

1. Actualizar `version` en `Cargo.toml`.
2. Documentar los cambios en `CHANGELOG.md`.
3. Hacer commit y crear el tag `vX.Y.Z`.
4. Empaquetar y subir con Velopack:

```powershell
dotnet tool install -g vpk
vpk pack --packId SetUpper --packVersion X.Y.Z --packDir target\release --mainExe setupper.exe --packTitle SetUpper --outputDir Releases
git tag vX.Y.Z
git push origin main vX.Y.Z
vpk upload github --repoUrl https://github.com/ixyren/SetUpper --publish --releaseName "SetUpper vX.Y.Z" --tag vX.Y.Z --token (gh auth token) --outputDir Releases
```

## Licencia

[MIT](LICENSE)
