<div align="center">
  <img src="https://raw.githubusercontent.com/soyelnyroxt/MCRust_SkinHost/refs/heads/main/icon.png" alt="Skin Host Icon" width="128" height="128" />
  <h1>Skin Host (<code>skin_host</code>)</h1>
  <p>
    <strong>Native client mod for Horizon / offline forks (Minecraft 26.4.1) to dynamically switch between Mojang, Ely.by, and TLauncher skin providers in-game instead of relying on static local skins.</strong>
  </p>
  <p>
    <img src="https://shields.io" alt="Minecraft 26.4.1" />
    <img src="https://shields.io" alt="Horizon API 0.2" />
    <img src="https://shields.io" alt="Rust" />
    <img src="https://shields.io" alt="MIT License" />
  </p>
  <p>
    <strong>Author / Autor:</strong> Nyroxt (<code>soyelnyroxt</code>)
  </p>
</div>

---

## 🇪🇸 Español

**Skin Host** es un mod nativo del lado del cliente escrito en Rust para **Horizon** y forks offline. En lugar de depender de skins locales estáticas, permite seleccionar en tiempo real el proveedor de skins directamente desde el menú de configuración del juego (**Mojang**, **Ely.by** o **TLauncher**) para cargar dinámicamente tanto tu propia apariencia como la de los demás jugadores.

### ¿Cómo funciona internamente?
1. **Selección dinámica en tiempo real:** Registra una opción nativa en **Opciones → Mods → Skin Host → Configuración** (`Mojang`, `Ely.by`, `TLauncher`) que actualiza el proveedor activo sin necesidad de reiniciar el juego.
2. **Resolución por proveedor:**
   - **TLauncher:** Consulta directamente la API de texturas por nombre de usuario (respetando mayúsculas y minúsculas) para obtener el enlace `.png` y el modelo del cuerpo (`Wide` o `Slim`).
   - **Mojang y Ely.by:** Realiza la búsqueda en dos pasos (resolución de UUID por nombre de usuario → consulta del perfil de sesión y decodificación de la propiedad `textures` en Base64).
3. **Caché asíncrona sin caída de FPS:** Las peticiones HTTPS y la decodificación de imágenes PNG (`64x64` y `64x32` a RGBA) se ejecutan en hilos secundarios (`std::thread`), evitando bloqueos o tirones en el renderizado.
4. **Aplicación local y multijugador:**
   - **Jugador local:** Crea y actualiza una textura dinámica en memoria y la aplica mediante el hook `resolve_player_skin` (funcionando en un jugador, LAN y servidores proxy/offline).
   - **Jugadores remotos:** Inyecta las URLs resueltas de los jugadores conectados en `update_remote_skins_body` mediante un mixin nativo.

### Compatibilidad
- **Juego:** Minecraft `26.4.1`
- **Compilación de Horizon:** `fbf1ec3bd1fa6b7749fb4e9c66f58f94a2e6c5b6` (API `0.2`, Mixins `4b21053b491513f3991272cca1898e39889de06c`)
- **Sistemas operativos:**
  - **Windows:** Compatible de forma nativa (usa Schannel para TLS; no requiere instalar nada extra).
  - **macOS:** Compatible de forma nativa (usa SecureTransport para TLS; no requiere instalar nada extra).
  - **Linux:** Compatible (usa OpenSSL del sistema mediante `native-tls`).

### Requisitos previos en Linux
El lanzador de **Horizon Atlas** descarga y gestiona automáticamente su propio toolchain portátil de Rust, por lo que no necesitas instalar `rustc` ni `cargo` manualmente.

Sin embargo, en distribuciones de **Linux** minimalistas, la compilación de `native-tls` (`openssl-sys`) requiere los encabezados de desarrollo de OpenSSL y `pkg-config`. Instálalos antes de compilar el mod:

- **Ubuntu / Debian / Linux Mint / Pop!_OS:**
  ```bash
  sudo apt update && sudo apt install -y pkg-config libssl-dev
  ```
- **Fedora / RHEL:**
  ```bash
  sudo dnf install -y pkg-config openssl-devel
  ```
- **Arch Linux / Manjaro:**
  ```bash
  sudo pacman -S --needed pkgconf openssl
  ```

### Instalación
1. Abre **Horizon Atlas** y entra a la pestaña **Mods** de tu instancia.
2. Haz clic en **Añadir un mod nativo desde GitHub** y pega el enlace de este repositorio:
   ```text
   no implementado aun, sera en la 1.1 - por ahora solo descarga el .hmod y copialo manualmente en tu carpeta nativa de mods
   ```
   *(Alternativamente, puedes descargar el archivo `skin_host-1.0.0.hmod` desde la sección [Releases](https://github.com) e importarlo manualmente).*
3. Cuando el lanzador solicite permiso para compilar código nativo, acepta la advertencia de confianza y pulsa **Jugar**.
4. Dentro del juego, ve a **Opciones → Mods → Skin Host → Configuración** y elige tu proveedor preferido (**Mojang**, **Ely.by** o **TLauncher**).

### Planes a futuro
Tenemos planeado añadir soporte para más proveedores como **SKlauncher** y una opción **Local** (para volver a jugar directamente con la skin local configurada en tu lanzador sin desinstalar el mod, por si en algún momento no te sientes cómodo con la carga remota).

---

## 🇺🇸 English

**Skin Host** is a native client-side mod written in Rust for **Horizon** and offline forks. Instead of relying on static local skins, it lets you switch between **Mojang**, **Ely.by**, and **TLauncher** skin providers directly in-game to dynamically resolve both your own appearance and remote players' skins.

### How It Works
1. **In-Game Provider Switcher:** Registers a native setting under **Options → Mods → Skin Host → Settings** (`Mojang`, `Ely.by`, `TLauncher`), allowing instant provider switching without restarting the client.
2. **Provider Resolution:**
   - **TLauncher:** Queries the texture profile endpoint directly using exact case-sensitive usernames to retrieve the `.png` texture URL and body model (`Wide` or `Slim`).
   - **Mojang & Ely.by:** Performs a two-step lookup (username-to-UUID lookup → session profile query and Base64 `textures` payload decoding).
3. **Non-Blocking Background Cache:** HTTPS requests and PNG-to-RGBA texture decoding (`64x64` and `64x32`) run off the main thread via `std::thread`, preventing frame drops.
4. **Local & Multiplayer Rendering:**
   - **Local Player:** Uploads a dynamic texture and applies it via `resolve_player_skin` across singleplayer, LAN, and offline/proxy servers.
   - **Remote Players:** Injects resolved skin URLs for tab-listed players into `update_remote_skins_body` via a native mixin.

### Compatibility
- **Game Version:** Minecraft `26.4.1`
- **Horizon Build:** `fbf1ec3bd1fa6b7749fb4e9c66f58f94a2e6c5b6` (API `0.2`, Mixins `4b21053b491513f3991272cca1898e39889de06c`)
- **Operating Systems:**
  - **Windows:** Fully supported out of the box (uses native Schannel TLS; zero external dependencies).
  - **macOS:** Fully supported out of the box (uses native SecureTransport TLS; zero external dependencies).
  - **Linux:** Supported (uses system OpenSSL via `native-tls`).

### Linux Prerequisites
**Horizon Atlas** automatically downloads and manages its own portable Rust toolchain, so you do not need to install Rust manually.

On minimal **Linux** distributions, compiling `native-tls` (`openssl-sys`) requires OpenSSL development headers and `pkg-config`:

- **Ubuntu / Debian / Linux Mint / Pop!_OS:**
  ```bash
  sudo apt update && sudo apt install -y pkg-config libssl-dev
  ```
- **Fedora / RHEL:**
  ```bash
  sudo dnf install -y pkg-config openssl-devel
  ```
- **Arch Linux / Manjaro:**
  ```bash
  sudo pacman -S --needed pkgconf openssl
  ```

### Installation
1. Open **Horizon Atlas** and navigate to your instance's **Mods** tab.
2. Click **Add a native mod from GitHub** and paste this repository URL:
   ```text
   not yet, coming in 1.1, for now, download the .hmod file and copy manually to your native mods folder
   ```
   *(Alternatively, download `skin_host-1.0.0.hmod` from [Releases](https://github.com) and install it manually).*
3. Grant native code build consent when prompted by the launcher and click **Play**.
4. In-game, open **Options → Mods → Skin Host → Settings** and pick your preferred skin host (**Mojang**, **Ely.by**, or **TLauncher**).

### Roadmap
We plan to add support for additional providers such as **SKlauncher**, as well as a **Local** mode (letting you fall back to the launcher's built-in local skin anytime without removing the mod, in case you ever prefer not to use remote skin fetching).
