# Multi-stage build para optimizar el tamaño de la imagen final
FROM rust:1.75-slim as builder

# Instalar dependencias del sistema necesarias para compilar
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Crear directorio de trabajo
WORKDIR /app

# Copiar archivos de configuración de Cargo
COPY Cargo.toml Cargo.lock ./

# Crear un proyecto dummy para cachear las dependencias
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Copiar el código fuente real
COPY src ./src

# Compilar la aplicación
RUN cargo build --release

# Imagen final más pequeña
FROM debian:bookworm-slim

# Instalar dependencias de runtime
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Crear usuario no-root para seguridad
RUN useradd -r -s /bin/false appuser

# Copiar el binario compilado
COPY --from=builder /app/target/release/api-rate-rust /usr/local/bin/api-rate-rust

# Cambiar al usuario no-root
USER appuser

# Exponer el puerto
EXPOSE 3000

# Variables de entorno por defecto
ENV PORT=3000
ENV REDIS_HOST=redis
ENV REDIS_PORT=6379
ENV CACHE_TTL_SEC=2
ENV RUST_LOG=api_rate_rust=info

# Comando por defecto
CMD ["api-rate-rust"]