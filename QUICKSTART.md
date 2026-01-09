# Inicio Rápido - API Rate Validator Rust

## 🚀 Inicio en 3 pasos

### 1. Preparar el entorno

```bash
# Clonar configuración
cp .env.example .env

# Iniciar Redis
docker-compose up -d

# Dar permisos al script de prueba (Linux/Mac)
chmod +x test-requests.sh
```

### 2. Compilar y ejecutar

```bash
# Compilar
cargo build --release

# Ejecutar
cargo run
```

### 3. Probar

```bash
# En otra terminal
./test-requests.sh
```

## 🎯 Test rápido manual

```bash
# Request válido
curl -X POST http://localhost:3000/validate \
  -H "Content-Type: application/json" \
  -H "client: test123" \
  -d '{"data": "test"}'

# Request duplicado (ejecutar inmediatamente)
curl -X POST http://localhost:3000/validate \
  -H "Content-Type: application/json" \
  -H "client: test123" \
  -d '{"data": "test"}'
```

**Resultado esperado:**
- Primer request: `200 OK`
- Segundo request: `409 Conflict`

## 🔧 Con Makefile (recomendado)

```bash
# Configuración completa
make dev-setup

# Ejecutar con recarga automática
make dev

# Test completo
make quick-test
```

## 📊 Test de rendimiento

```bash
# Test de carga básico
cargo test --release load_test_basic --ignored -- --nocapture

# Test de detección de duplicados
cargo test --release load_test_duplicate_detection --ignored -- --nocapture
```

## 🐛 Troubleshooting

### Redis no conecta
```bash
# Verificar Redis
docker-compose ps
docker-compose logs redis

# Reiniciar Redis
docker-compose restart redis
```

### Puerto ocupado
```bash
# Cambiar puerto en .env
echo "PORT=3001" >> .env
```

### Problemas de compilación
```bash
# Limpiar y recompilar
cargo clean
cargo build
```

## 🔄 Migración desde NestJS

Si tienes el servicio NestJS corriendo:

1. **Detener NestJS:** `Ctrl+C` en la terminal del servicio NestJS
2. **Iniciar Rust:** `cargo run` en este directorio
3. **Mismo Redis:** Ambos servicios pueden usar la misma instancia de Redis
4. **Misma API:** Los clientes funcionan sin cambios

## 📈 Comparación rápida

| Acción | NestJS | Rust |
|--------|--------|------|
| Inicio | ~3s | ~50ms |
| Memoria | ~60MB | ~8MB |
| Build | ~30s | ~15s |

¡Listo para usar! 🎉