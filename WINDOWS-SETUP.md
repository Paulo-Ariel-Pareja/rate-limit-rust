# Configuración para Windows

## 🚨 Error: `linker 'link.exe' not found`

Este error indica que faltan las herramientas de compilación de Microsoft Visual Studio.

## Solución Rápida

### Opción 1: Script Automático (Recomendado)

#### 1. Instalar Visual Studio Build Tools
1. Descargar desde: https://visualstudio.microsoft.com/visual-cpp-build-tools/
2. Ejecutar el instalador
3. Seleccionar **"C++ build tools"**
4. En la pestaña "Individual components", asegurar que estén marcados:
   - ✅ MSVC v143 - VS 2022 C++ x64/x86 build tools
   - ✅ Windows 11 SDK (o Windows 10 SDK)
   - ✅ CMake tools for Visual Studio (opcional)

#### 2. Instalar Rust
```powershell
# Descargar e instalar desde rustup.rs
Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile "$env:TEMP\rustup-init.exe"
& "$env:TEMP\rustup-init.exe" -y
```

#### 3. Reiniciar Terminal
```powershell
# Cerrar y abrir nueva terminal, luego verificar:
cargo --version
rustc --version
```

## Verificar Instalación

```powershell
# Probar compilación
cargo new test-project --bin
cd test-project
cargo build
```

Si funciona, ¡ya puedes compilar el proyecto!

### Opción A: Usar GNU Toolchain
```powershell
# Instalar toolchain GNU en lugar de MSVC
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
```

### Opción B: Usar WSL (Windows Subsystem for Linux)
```powershell
# 1. Instalar WSL
wsl --install

# 2. En WSL, instalar Rust normalmente
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Opción C: Usar Docker
```powershell
# Compilar usando Docker
docker run --rm -v ${PWD}:/app -w /app rust:1.75 cargo build --release
```

## Troubleshooting

### Error: "Windows SDK not found"
```powershell
# Instalar Windows SDK manualmente
# Descargar desde: https://developer.microsoft.com/en-us/windows/downloads/windows-sdk/
```

### Error: "VCVARSALL.BAT not found"
```powershell
# Verificar instalación de Visual Studio Build Tools
"${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64
```

### Variables de Entorno
Si cargo no se encuentra después de la instalación:
```powershell
# Agregar manualmente al PATH
$env:PATH += ";$env:USERPROFILE\.cargo\bin"

# O reiniciar completamente la computadora
```

## Verificación Final

Una vez todo instalado:

```powershell
cd api-rate-rust
cargo build --release
```

Debería compilar sin errores. Si funciona:

```powershell
# Configurar y ejecutar
cp .env.example .env
docker-compose up -d  # Para Redis
cargo run
```

## Ayuda Adicional

Si sigues teniendo problemas:

1. **Reinicia completamente tu computadora** después de instalar las herramientas
2. **Ejecuta PowerShell como Administrador**
3. **Verifica que tienes suficiente espacio en disco** (Visual Studio Build Tools necesita ~3GB)
4. **Desactiva temporalmente el antivirus** durante la instalación

### Contacto
Si nada funciona, comparte el error completo y la salida de:
```powershell
rustc --version --verbose
cargo --version --verbose
```