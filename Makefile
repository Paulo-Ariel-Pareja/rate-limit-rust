# API Rate Validator Rust - Makefile

.PHONY: help build run test clean docker redis-up redis-down dev release

# Variables
BINARY_NAME := api-rate-rust
DOCKER_IMAGE := api-rate-rust
PORT := 3000

help: ## Mostrar esta ayuda
	@echo "API Rate Validator Rust - Comandos disponibles:"
	@echo ""
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}'

build: ## Compilar el proyecto
	cargo build

release: ## Compilar optimizado para producción
	cargo build --release

run: ## Ejecutar en modo desarrollo
	cargo run

dev: ## Ejecutar con recarga automática (requiere cargo-watch)
	cargo watch -x run

test: ## Ejecutar tests
	cargo test

test-load: ## Ejecutar test de carga básico
	.\load-test.ps1 -Concurrent 20 -Total 200

test-load-quick: ## Test de carga rápido
	.\run-load-tests.ps1 quick

test-load-heavy: ## Test de carga pesado
	.\run-load-tests.ps1 heavy

test-load-nodejs: ## Test de carga con Node.js (más rápido)
	.\run-load-tests.ps1 nodejs

test-load-rust: ## Tests de carga completos en Rust
	.\run-load-tests.ps1 rust

test-load-all: ## Ejecutar todos los tests de carga
	.\run-load-tests.ps1 all

clean: ## Limpiar archivos de compilación
	cargo clean

check: ## Verificar código sin compilar
	cargo check

fmt: ## Formatear código
	cargo fmt

clippy: ## Ejecutar linter
	cargo clippy -- -D warnings

redis-up: ## Iniciar Redis con Docker Compose
	docker-compose up -d

redis-down: ## Detener Redis
	docker-compose down

redis-logs: ## Ver logs de Redis
	docker-compose logs -f redis

setup: ## Configuración inicial del proyecto
	@echo "🔧 Configurando proyecto..."
	@cp .env.example .env || echo "⚠️  .env ya existe"
	@chmod +x test-requests.sh
	@echo "✅ Configuración completada"
	@echo "💡 Edita .env si necesitas cambiar la configuración"

docker-build: ## Construir imagen Docker
	docker build -t $(DOCKER_IMAGE) .

docker-run: ## Ejecutar con Docker
	docker run -p $(PORT):$(PORT) --env-file .env $(DOCKER_IMAGE)

install-tools: ## Instalar herramientas de desarrollo
	cargo install cargo-watch

quick-test: redis-up ## Test rápido completo
	@echo "🚀 Iniciando test rápido..."
	@sleep 2
	@cargo run &
	@SERVER_PID=$$!; \
	sleep 3; \
	./test-requests.sh; \
	kill $$SERVER_PID

all: clean build test ## Compilar y probar todo

# Comandos de desarrollo
dev-setup: setup install-tools redis-up ## Configuración completa para desarrollo
	@echo "🎉 Entorno de desarrollo listo!"
	@echo "   Ejecuta 'make dev' para iniciar con recarga automática"

production: clean release ## Preparar para producción
	@echo "🚀 Binario de producción listo en: ./target/release/$(BINARY_NAME)"

# Información del sistema
info: ## Mostrar información del sistema
	@echo "📋 Información del sistema:"
	@echo "   Rust version: $$(rustc --version)"
	@echo "   Cargo version: $$(cargo --version)"
	@echo "   Binary name: $(BINARY_NAME)"
	@echo "   Docker image: $(DOCKER_IMAGE)"
	@echo "   Port: $(PORT)"