# Propuesta: distribución e instalación

Cómo instalar `nudo` y `nudod` en macOS, Linux y Windows sin tener que compilarlos, con una línea `curl … | sh` y su equivalente en PowerShell.

## Situación actual

- Solo se instala desde el código: rustup y `cargo install --path crates/nudo-cli` y `crates/nudod`. Los binarios quedan en `~/.cargo/bin`.
- **macOS y Linux** funcionan: modo local con arranque automático de `nudod` y, en Linux, servidor con Docker Compose.
- **Windows** compila, pero no funcionaría:
  1. **Rutas:** `home()` en `crates/nudo-core/src/config.rs` solo lee `HOME`, que en Windows no suele existir (allí es `USERPROFILE`). Sin él no hay configuración, base de datos ni log. Habría que usar `%APPDATA%` y `%LOCALAPPDATA%`, por ejemplo con el crate `dirs`.
  2. **Arranque automático:** en `crates/nudo-cli/src/autostart.rs`, la forma de separar `nudod` del terminal (`process_group`) solo existe para Unix. En Windows hace falta `DETACHED_PROCESS` o `CREATE_NO_WINDOW` para que no abra una consola ni se cierre con ella.
  3. **Parada:** `nudod` solo escucha Ctrl+C en Windows. `nudo stop` funciona porque va por HTTP (`/shutdown`), pero la copia final se pierde si Windows lo cierra de otra manera.

## Instaladores de una línea

macOS y Linux:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/<usuario>/nudo/releases/latest/download/nudo-installer.sh | sh
```

Windows (`irm` descarga el script e `iex` lo ejecuta; `-ExecutionPolicy Bypass` evita que lo bloquee la política de ejecución de scripts):

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/<usuario>/nudo/releases/latest/download/nudo-installer.ps1 | iex"
```

Así se instalan también uv, Bun y Deno. Para actualizar se vuelve a ejecutar la misma línea.

### Qué hace cada script

1. Detecta el sistema y el procesador (`uname` en `sh`; en PowerShell, `$env:PROCESSOR_ARCHITECTURE`).
2. Descarga de la release el archivo que toca: un `.tar.gz` en macOS y Linux, un `.zip` en Windows.
3. Comprueba su checksum.
4. Copia `nudo` y `nudod` a una carpeta del usuario, sin sudo ni permisos de administrador: `~/.local/bin` en macOS y Linux, y `%LOCALAPPDATA%\nudo\bin` en Windows.
5. Añade esa carpeta al `PATH` si no está. En Windows se cambia el `PATH` del usuario, no el del sistema (`[Environment]::SetEnvironmentVariable(..., "User")`). Hace falta abrir un terminal nuevo para que se note.

### Particularidades de Windows

- **Sin firma:** al descargar con `irm`, el `.exe` no recibe la marca de «descargado de Internet», así que SmartScreen suele no avisar. Defender sí puede analizarlo, y alguna vez da falsos positivos con binarios nuevos sin firmar.
- **ARM:** compilar también `aarch64-pc-windows-msvc`, o dejar que los portátiles ARM usen la versión x86_64, que funciona emulada.

## Herramienta: dist

No escribir los scripts a mano, sino usar [dist](https://github.com/axodotdev/cargo-dist) (antes cargo-dist), la herramienta de facto para esto en Rust. Con `dist init`:

- Genera un workflow de CI que, al crear un tag `v0.x.y`, compila para cada sistema y procesador y publica la release.
- Genera y sube `nudo-installer.sh` y `nudo-installer.ps1`, con checksums y la gestión del `PATH` resuelta.
- Opcionalmente, también una fórmula de Homebrew y un `.msi`.

Targets:

| Sistema | Targets |
|---|---|
| macOS | `aarch64-apple-darwin`, `x86_64-apple-darwin` |
| Linux | `aarch64-unknown-linux-musl`, `x86_64-unknown-linux-musl` (estáticos, como la imagen Docker) |
| Windows | `x86_64-pc-windows-msvc` y, opcionalmente, `aarch64-pc-windows-msvc` |

### Dónde se compila

dist genera el CI para **GitHub Actions**. Para hacer las releases en Forgejo habría que adaptar el workflow a Forgejo Actions y tener runners de macOS y Windows. Lo más sencillo es compilar y publicar las releases en GitHub y seguir desarrollando en Forgejo.

## Otras piezas relacionadas

- Publicar la imagen Docker en un registro (ghcr.io), para no tener que construirla con `build: .`.
- `nudod service install` para tener `nudod` siempre encendido: launchd (macOS), systemd (Linux) y servicio de Windows.
- Más adelante, la app Tauri: `.dmg` en macOS (sin firmar ni notarizar, Gatekeeper avisará), `.AppImage`, `.deb` o `.rpm` en Linux, y `.msi` o `.exe` (NSIS) en Windows.

## Orden propuesto

Una rama con dos commits:

1. Soporte de Windows: rutas con `%APPDATA%`/`%LOCALAPPDATA%` y arranque de `nudod` separado de la consola.
2. `dist init`: workflow de releases e instaladores `sh` y PowerShell.
