# Instalación Manual de Visual Studio Build Tools

## Pasos Simples

### 1. Descargar
Ve a: https://visualstudio.microsoft.com/visual-cpp-build-tools/
Haz clic en "Download Build Tools"

### 2. Ejecutar el instalador
- Ejecuta el archivo descargado (vs_buildtools.exe)
- Se abrirá Visual Studio Installer

### 3. Seleccionar componentes
En el instalador:
- Selecciona **"C++ build tools"** (la primera opción)
- En "Installation details" (lado derecho), verifica que estén marcados:
  - ✅ MSVC v143 - VS 2022 C++ x64/x86 build tools (latest)
  - ✅ Windows 11 SDK (10.0.22621.0) o similar
  - ✅ CMake tools for Visual Studio (opcional pero recomendado)

### 4. Instalar
- Haz clic en "Install"
- Espera 10-15 minutos (descarga ~3GB)

### 5. Verificar
Después de la instalación:
1. **CIERRA completamente PowerShell**
2. **Abre nueva terminal PowerShell**
3. Ejecuta: `cargo build --release`

## Si sigue fallando

### Opción A: Reiniciar computadora
Después de instalar, reinicia completamente tu PC.

### Opción B: Verificar instalación
```powershell
# Verificar que se instaló correctamente
"${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64
```

### Opción C: Usar toolchain GNU
```powershell
# Cambiar a toolchain GNU (alternativa)
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
cargo build --release
```

### Opción D: Usar Docker
```powershell
# Compilar con Docker (si tienes Docker instalado)
docker run --rm -v ${PWD}:/app -w /app rust:1.75 cargo build --release
```

## Resultado esperado
Después de instalar correctamente, `cargo build --release` debería funcionar sin el error del linker.