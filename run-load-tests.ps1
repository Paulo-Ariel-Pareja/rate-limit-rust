# Script para ejecutar todos los tests de carga
param(
    [string]$TestType = "all"
)

Write-Host "🧪 Ejecutando tests de carga para API Rate Validator Rust" -ForegroundColor Green
Write-Host "=" * 60 -ForegroundColor Cyan

# Verificar que el servicio esté ejecutándose
try {
    $health = Invoke-RestMethod -Uri "http://localhost:3000/health" -Method POST -ErrorAction Stop
    Write-Host "✅ Servicio está ejecutándose correctamente" -ForegroundColor Green
} catch {
    Write-Host "❌ Error: El servicio no está ejecutándose en http://localhost:3000" -ForegroundColor Red
    Write-Host "   Inicia el servicio con: cargo run --release" -ForegroundColor Yellow
    exit 1
}

Write-Host ""

switch ($TestType.ToLower()) {
    "quick" {
        Write-Host "🏃 Ejecutando test rápido..." -ForegroundColor Yellow
        .\load-test.ps1 -Concurrent 5 -Total 50 -Clients 3
    }
    
    "medium" {
        Write-Host "🚶 Ejecutando test mediano..." -ForegroundColor Yellow
        .\load-test.ps1 -Concurrent 20 -Total 200 -Clients 5
    }
    
    "heavy" {
        Write-Host "🏋️ Ejecutando test pesado..." -ForegroundColor Yellow
        .\load-test.ps1 -Concurrent 50 -Total 1000 -Clients 10
    }
    
    "nodejs" {
        Write-Host "🟢 Ejecutando test con Node.js (más rápido)..." -ForegroundColor Yellow
        if (Get-Command node -ErrorAction SilentlyContinue) {
            node load-test.js --concurrent=30 --total=500 --clients=8
        } else {
            Write-Host "❌ Node.js no está instalado" -ForegroundColor Red
            Write-Host "   Descarga desde: https://nodejs.org/" -ForegroundColor Yellow
        }
    }
    
    "rust" {
        Write-Host "🦀 Ejecutando tests de Rust (más completos)..." -ForegroundColor Yellow
        Write-Host "1. Test de carga completo..." -ForegroundColor Cyan
        cargo test --release load_test_comprehensive --ignored -- --nocapture
        
        Write-Host "`n2. Test de detección de duplicados..." -ForegroundColor Cyan
        cargo test --release load_test_duplicate_detection --ignored -- --nocapture
        
        Write-Host "`n3. Test de estrés..." -ForegroundColor Cyan
        cargo test --release load_test_stress --ignored -- --nocapture
    }
    
    "all" {
        Write-Host "🎯 Ejecutando TODOS los tests..." -ForegroundColor Yellow
        
        Write-Host "`n1️⃣ Test rápido (PowerShell)..." -ForegroundColor Cyan
        .\load-test.ps1 -Concurrent 10 -Total 100 -Clients 5
        
        if (Get-Command node -ErrorAction SilentlyContinue) {
            Write-Host "`n2️⃣ Test mediano (Node.js)..." -ForegroundColor Cyan
            node load-test.js --concurrent=25 --total=300 --clients=6
        }
        
        Write-Host "`n3️⃣ Test de duplicados (Rust)..." -ForegroundColor Cyan
        cargo test --release load_test_duplicate_detection --ignored -- --nocapture
        
        Write-Host "`n4️⃣ Test de estrés (Rust)..." -ForegroundColor Cyan
        cargo test --release load_test_stress --ignored -- --nocapture
    }
    
    default {
        Write-Host "❌ Tipo de test no válido: $TestType" -ForegroundColor Red
        Write-Host "Tipos disponibles:" -ForegroundColor Yellow
        Write-Host "   quick   - Test rápido (50 requests)" -ForegroundColor White
        Write-Host "   medium  - Test mediano (200 requests)" -ForegroundColor White
        Write-Host "   heavy   - Test pesado (1000 requests)" -ForegroundColor White
        Write-Host "   nodejs  - Test con Node.js (500 requests)" -ForegroundColor White
        Write-Host "   rust    - Tests completos de Rust" -ForegroundColor White
        Write-Host "   all     - Todos los tests" -ForegroundColor White
        Write-Host ""
        Write-Host "Ejemplos:" -ForegroundColor Cyan
        Write-Host "   .\run-load-tests.ps1 quick" -ForegroundColor White
        Write-Host "   .\run-load-tests.ps1 nodejs" -ForegroundColor White
        Write-Host "   .\run-load-tests.ps1 all" -ForegroundColor White
        exit 1
    }
}

Write-Host ""
Write-Host "✅ Tests de carga completados!" -ForegroundColor Green