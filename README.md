# API Rate Validator - Rust

API REST desarrollada en Rust para validar si un request es duplicado o no. Utiliza Redis para permitir escalado horizontal y alta eficiencia.

## Características

- ✅ Validación de requests duplicados en ventana configurable (default: 2 segundos)
- ✅ Identificación basada en body + header `client`
- ✅ Uso de Redis para escalado horizontal
- ✅ Alta eficiencia y rendimiento con Rust
- ✅ Logging estructurado con tracing
- ✅ Manejo robusto de errores
- ✅ Compatible con la API NestJS original

## Requisitos

- Rust >= 1.70
- Redis (puede ejecutarse con Docker)

## Instalación

### 1. Instalar Rust

```bash
Ver [manual-install.md](manual-install.md) para guía completa.
```

### 2. Compilar el proyecto

```bash
# Compilar
cargo build --release
```

### 3. Configuración

El servicio se configura mediante variables de entorno. Crea un archivo `.env` en la raíz del proyecto basándote en `.env.example`.

```bash
cp .env.example .env
```

### Variables de Entorno

#### Servidor
- `PORT`: Puerto en el que el servidor escuchará (default: 3000)

#### Redis
- `REDIS_HOST`: Host de Redis (default: localhost)
- `REDIS_PORT`: Puerto de Redis (default: 6379)
- `REDIS_PASSWORD`: Contraseña de Redis (opcional)

#### Cache
- `CACHE_TTL_SEC`: TTL (Time To Live) del cache en segundos (default: 2)

#### Logging
- `RUST_LOG`: Nivel de logging (default: api_rate_rust=info,tower_http=info)

### Ejemplo de archivo .env

```env
PORT=3000
REDIS_HOST=localhost
REDIS_PORT=6379
REDIS_PASSWORD=
CACHE_TTL_SEC=2
RUST_LOG=api_rate_rust=info,tower_http=info
```

## Ejecutar Redis con Docker

### Opción 1: Docker Compose (recomendado)
```bash
docker-compose up -d
```

### Opción 2: Docker directo
```bash
docker run --name redis -p 6379:6379 -d redis:7-alpine
```

## Ejecutar la aplicación

### Desarrollo
```bash
cargo run
```

### Producción
```bash
# Compilar optimizado
cargo build --release

# Ejecutar binario
./target/release/api-rate-rust
```

### Con logging detallado
```bash
RUST_LOG=debug cargo run
```

## Endpoints

### POST /validate

Valida si un request es duplicado.

**Headers requeridos:**
- `client`: Identificador del cliente
- `Content-Type`: application/json

**Body:** Cualquier JSON válido

**Respuestas:**
- `200 OK`: Request válido (no duplicado)
  ```json
  {
    "message": "Solicitud procesada exitosamente",
    "timestamp": "2024-01-15T10:30:45.123Z"
  }
  ```
- `400 Bad Request`: Falta el header `client`
  ```json
  {
    "statusCode": 400,
    "message": "Header \"client\" es requerido",
    "timestamp": "2024-01-15T10:30:45.123Z"
  }
  ```
- `409 Conflict`: Request duplicado detectado
  ```json
  {
    "statusCode": 409,
    "message": "Solicitud duplicada detectada",
    "error": "Duplicate Request",
    "timestamp": "2024-01-15T10:30:45.123Z"
  }
  ```

### POST /health

Health check del servicio.

**Respuesta:**
- `200 OK`: Servicio funcionando correctamente
  ```json
  {
    "status": "ok",
    "timestamp": "2024-01-15T10:30:45.123Z"
  }
  ```

## Ejemplo de uso

```bash
# Request válido
curl -X POST http://localhost:3000/validate \
  -H "Content-Type: application/json" \
  -H "client: client123" \
  -d '{"key": "value", "data": "test"}'

# Request duplicado (ejecutar inmediatamente después del anterior)
curl -X POST http://localhost:3000/validate \
  -H "Content-Type: application/json" \
  -H "client: client123" \
  -d '{"key": "value", "data": "test"}'

# Health check
curl -X POST http://localhost:3000/health
```

El segundo request debería retornar un error 409 (Conflict) indicando que es un duplicado.

## Scripts de prueba

### Prueba básica con curl

```bash
# Dar permisos y ejecutar
chmod +x test-requests.sh
./test-requests.sh
```

### Prueba de carga con Rust

```bash
# Test de carga básico
cargo test load_test_basic --ignored -- --nocapture

# Test de detección de duplicados
cargo test load_test_duplicate_detection --ignored -- --nocapture

# Test de expiración TTL
cargo test load_test_ttl_expiration --ignored -- --nocapture
```

## Comparación de rendimiento

### Rust vs NestJS

| Métrica | Rust | NestJS |
|---------|------|--------|
| Memoria base | ~5-10 MB | ~50-80 MB |
| Tiempo de inicio | ~50ms | ~2-3s |
| Requests/seg* | ~15,000-25,000 | ~5,000-8,000 |
| Latencia p99* | ~5-10ms | ~20-50ms |

*Los números pueden variar según el hardware y configuración

## Arquitectura

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   HTTP Client   │───▶│   Axum Server   │───▶│   Redis Cache   │
└─────────────────┘    └─────────────────┘    └─────────────────┘
                              │
                              ▼
                       ┌─────────────────┐
                       │ ValidationService│
                       │                 │
                       │ • Hash SHA256   │
                       │ • JSON Normalize│
                       │ • TTL Management│
                       └─────────────────┘
```

## Desarrollo

### Estructura del proyecto

```
src/
├── main.rs          # Punto de entrada y configuración del servidor
├── config.rs        # Configuración desde variables de entorno
├── error.rs         # Manejo de errores y respuestas HTTP
├── handlers.rs      # Handlers HTTP para los endpoints
└── service.rs       # Lógica de negocio y validación
```

### Compilar para producción

```bash
# Compilación optimizada
cargo build --release

# Con optimizaciones adicionales
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

### Docker

```dockerfile
# Dockerfile
FROM rust:1.75 as builder

WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/api-rate-rust /usr/local/bin/api-rate-rust

EXPOSE 3000
CMD ["api-rate-rust"]
```

```bash
# Construir imagen
docker build -t api-rate-rust .

# Ejecutar contenedor
docker run -p 3000:3000 --env-file .env api-rate-rust
```

## Troubleshooting

### Error de conexión a Redis
```
Error de Redis: Connection refused
```
**Solución:** Verificar que Redis esté ejecutándose:
```bash
docker-compose up -d
# o
redis-server
```

### Puerto en uso
```
Error: Address already in use
```
**Solución:** Cambiar el puerto en `.env` o terminar el proceso que usa el puerto:
```bash
# Linux/Mac
lsof -ti:3000 | xargs kill -9

# Windows
netstat -ano | findstr :3000
taskkill /PID <PID> /F
```

### Problemas de compilación en Windows
```
error: linker `link.exe` not found
```
**Solución:** Ver [WINDOWS-SETUP.md](WINDOWS-SETUP.md) para guía completa.

### Problemas generales de compilación
```bash
# Limpiar y recompilar
cargo clean
cargo build --release
```

## Comandos útiles con Makefile

```bash
# Configuración inicial completa
make dev-setup

# Ejecutar con recarga automática
make dev

# Test rápido completo
make quick-test

# Ver todos los comandos disponibles
make help
```

## Licencia

MIT