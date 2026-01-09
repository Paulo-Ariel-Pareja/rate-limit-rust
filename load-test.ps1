# Test de carga para API Rate Validator Rust
param(
    [int]$Concurrent = 10,
    [int]$Total = 100,
    [string]$Url = "http://localhost:3000",
    [int]$Clients = 5,
    [int]$Duration = 0
)

Write-Host "🚀 Iniciando test de carga..." -ForegroundColor Green
Write-Host "📊 Configuración:" -ForegroundColor Cyan
Write-Host "   URL: $Url" -ForegroundColor White
Write-Host "   Requests totales: $Total" -ForegroundColor White
Write-Host "   Concurrencia: $Concurrent" -ForegroundColor White
Write-Host "   Clientes únicos: $Clients" -ForegroundColor White
Write-Host ""

$startTime = Get-Date
$jobs = @()
$results = @()

# Función para hacer un request
$scriptBlock = {
    param($Url, $RequestId, $ClientId, $Body)
    
    try {
        $headers = @{
            "Content-Type" = "application/json"
            "client" = $ClientId
        }
        
        $requestStart = Get-Date
        $response = Invoke-RestMethod -Uri "$Url/validate" -Method POST -Headers $headers -Body $Body -ErrorAction Stop
        $requestEnd = Get-Date
        $duration = ($requestEnd - $requestStart).TotalMilliseconds
        
        return @{
            RequestId = $RequestId
            StatusCode = 200
            Duration = $duration
            Success = $true
            Response = $response
        }
    } catch {
        $requestEnd = Get-Date
        $duration = ($requestEnd - $requestStart).TotalMilliseconds
        $statusCode = 500
        
        if ($_.Exception.Response) {
            $statusCode = $_.Exception.Response.StatusCode.value__
        }
        
        return @{
            RequestId = $RequestId
            StatusCode = $statusCode
            Duration = $duration
            Success = ($statusCode -eq 409)  # 409 también es éxito (duplicado)
            Error = $_.Exception.Message
        }
    }
}

Write-Host "⏳ Enviando requests..." -ForegroundColor Yellow

# Enviar requests en lotes para controlar concurrencia
for ($i = 0; $i -lt $Total; $i += $Concurrent) {
    $batchJobs = @()
    
    # Crear lote de jobs
    for ($j = 0; $j -lt $Concurrent -and ($i + $j) -lt $Total; $j++) {
        $requestId = $i + $j
        $clientId = "load-test-client-$($requestId % $Clients)"
        $body = @{
            request_id = $requestId
            timestamp = (Get-Date).ToString("yyyy-MM-ddTHH:mm:ss.fffZ")
            data = "load-test-data-$requestId"
            batch = [math]::Floor($requestId / 10)
        } | ConvertTo-Json -Compress
        
        $job = Start-Job -ScriptBlock $scriptBlock -ArgumentList $Url, $requestId, $clientId, $body
        $batchJobs += $job
    }
    
    # Esperar que termine el lote
    $batchResults = $batchJobs | Wait-Job | Receive-Job
    $results += $batchResults
    
    # Limpiar jobs
    $batchJobs | Remove-Job
    
    # Mostrar progreso
    $completed = [math]::Min($i + $Concurrent, $Total)
    $percent = [math]::Round(($completed / $Total) * 100, 1)
    Write-Host "   Progreso: $completed/$Total ($percent%)" -ForegroundColor Gray
}

$endTime = Get-Date
$totalDuration = ($endTime - $startTime).TotalSeconds

# Analizar resultados
$successful = ($results | Where-Object { $_.Success -and $_.StatusCode -eq 200 }).Count
$duplicates = ($results | Where-Object { $_.StatusCode -eq 409 }).Count
$errors = ($results | Where-Object { -not $_.Success }).Count

$durations = $results | ForEach-Object { $_.Duration } | Sort-Object
$avgDuration = ($durations | Measure-Object -Average).Average
$minDuration = ($durations | Measure-Object -Minimum).Minimum
$maxDuration = ($durations | Measure-Object -Maximum).Maximum

# Calcular percentiles
$p50Index = [math]::Floor($durations.Count * 0.5)
$p90Index = [math]::Floor($durations.Count * 0.9)
$p95Index = [math]::Floor($durations.Count * 0.95)
$p99Index = [math]::Floor($durations.Count * 0.99)

$p50 = if ($p50Index -lt $durations.Count) { $durations[$p50Index] } else { $durations[-1] }
$p90 = if ($p90Index -lt $durations.Count) { $durations[$p90Index] } else { $durations[-1] }
$p95 = if ($p95Index -lt $durations.Count) { $durations[$p95Index] } else { $durations[-1] }
$p99 = if ($p99Index -lt $durations.Count) { $durations[$p99Index] } else { $durations[-1] }

$rps = $results.Count / $totalDuration

# Mostrar resultados
Write-Host ""
Write-Host "🎯 RESULTADOS DEL TEST DE CARGA" -ForegroundColor Green
Write-Host "=" * 50 -ForegroundColor Cyan

Write-Host "📊 Requests:" -ForegroundColor Cyan
Write-Host "   Total enviados: $($results.Count)" -ForegroundColor White
Write-Host "   Exitosos (200): $successful ($([math]::Round(($successful / $results.Count) * 100, 1))%)" -ForegroundColor Green
Write-Host "   Duplicados (409): $duplicates ($([math]::Round(($duplicates / $results.Count) * 100, 1))%)" -ForegroundColor Yellow
Write-Host "   Errores: $errors ($([math]::Round(($errors / $results.Count) * 100, 1))%)" -ForegroundColor Red

Write-Host ""
Write-Host "⚡ Rendimiento:" -ForegroundColor Cyan
Write-Host "   Tiempo total: $([math]::Round($totalDuration, 2))s" -ForegroundColor White
Write-Host "   Requests/segundo: $([math]::Round($rps, 2))" -ForegroundColor White
Write-Host "   Latencia promedio: $([math]::Round($avgDuration, 2))ms" -ForegroundColor White
Write-Host "   Latencia mínima: $([math]::Round($minDuration, 2))ms" -ForegroundColor White
Write-Host "   Latencia máxima: $([math]::Round($maxDuration, 2))ms" -ForegroundColor White

Write-Host ""
Write-Host "📈 Percentiles:" -ForegroundColor Cyan
Write-Host "   p50 (mediana): $([math]::Round($p50, 2))ms" -ForegroundColor White
Write-Host "   p90: $([math]::Round($p90, 2))ms" -ForegroundColor White
Write-Host "   p95: $([math]::Round($p95, 2))ms" -ForegroundColor White
Write-Host "   p99: $([math]::Round($p99, 2))ms" -ForegroundColor White

# Evaluación
Write-Host ""
Write-Host "🏆 Evaluación:" -ForegroundColor Cyan
if ($rps -gt 100) {
    Write-Host "   ✅ Excelente throughput (>100 RPS)" -ForegroundColor Green
} elseif ($rps -gt 50) {
    Write-Host "   ✅ Buen throughput (>50 RPS)" -ForegroundColor Green
} else {
    Write-Host "   ⚠️  Throughput bajo (<50 RPS)" -ForegroundColor Yellow
}

if ($avgDuration -lt 100) {
    Write-Host "   ✅ Excelente latencia (<100ms)" -ForegroundColor Green
} elseif ($avgDuration -lt 500) {
    Write-Host "   ✅ Buena latencia (<500ms)" -ForegroundColor Green
} else {
    Write-Host "   ⚠️  Latencia alta (>500ms)" -ForegroundColor Yellow
}

$errorRate = $errors / $results.Count
if ($errorRate -lt 0.01) {
    Write-Host "   ✅ Excelente confiabilidad (<1% errores)" -ForegroundColor Green
} elseif ($errorRate -lt 0.05) {
    Write-Host "   ✅ Buena confiabilidad (<5% errores)" -ForegroundColor Green
} else {
    Write-Host "   ⚠️  Alta tasa de errores (>5%)" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "💡 Para más carga, usa:" -ForegroundColor Cyan
Write-Host "   .\load-test.ps1 -Concurrent 50 -Total 1000" -ForegroundColor White