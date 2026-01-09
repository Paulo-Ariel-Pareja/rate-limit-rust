use reqwest::Client;
use serde_json::json;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use tokio::time::sleep;

#[tokio::test]
#[ignore] // Usar --ignored para ejecutar este test
async fn load_test_comprehensive() {
    let base_url = "http://localhost:3000";
    let client = Arc::new(Client::new());
    
    println!("🚀 Iniciando test de carga completo...");
    println!("📊 Configuración:");
    println!("   - URL: {}", base_url);
    println!("   - Requests totales: 1000");
    println!("   - Concurrencia: 50");
    println!("   - Clientes únicos: 10");
    println!();

    let start_time = Instant::now();
    let semaphore = Arc::new(Semaphore::new(50)); // Máximo 50 requests concurrentes
    
    let mut handles = vec![];
    let mut stats = LoadTestStats::new();

    // Generar 1000 requests
    for i in 0..1000 {
        let client = Arc::clone(&client);
        let semaphore = Arc::clone(&semaphore);
        let url = format!("{}/validate", base_url);
        
        let handle = tokio::spawn(async move {
            let _permit = semaphore.acquire().await.unwrap();
            
            let client_id = format!("load-test-client-{}", i % 10); // 10 clientes diferentes
            let request_start = Instant::now();
            
            let response = client
                .post(&url)
                .header("Content-Type", "application/json")
                .header("client", &client_id)
                .json(&json!({
                    "request_id": i,
                    "timestamp": chrono::Utc::now().timestamp_millis(),
                    "data": format!("load-test-data-{}", i),
                    "batch": i / 100
                }))
                .send()
                .await;
                
            let duration = request_start.elapsed();
            
            match response {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    RequestResult {
                        request_id: i,
                        status_code: status,
                        duration,
                        success: status == 200 || status == 409,
                        is_duplicate: status == 409,
                    }
                }
                Err(_) => RequestResult {
                    request_id: i,
                    status_code: 500,
                    duration,
                    success: false,
                    is_duplicate: false,
                },
            }
        });
        
        handles.push(handle);
        
        // Pequeño delay para simular carga realista
        if i % 10 == 0 {
            sleep(Duration::from_millis(1)).await;
        }
    }

    // Recopilar resultados
    println!("⏳ Esperando resultados...");
    for handle in handles {
        match handle.await {
            Ok(result) => stats.add_result(result),
            Err(_) => stats.errors += 1,
        }
    }

    let total_duration = start_time.elapsed();
    stats.print_results(total_duration);
}

#[tokio::test]
#[ignore]
async fn load_test_duplicate_detection() {
    let base_url = "http://localhost:3000";
    let client = Arc::new(Client::new());
    
    println!("🔍 Test de detección de duplicados bajo carga...");
    
    // Enviar el mismo request 100 veces concurrentemente
    let semaphore = Arc::new(Semaphore::new(20));
    let mut handles = vec![];
    
    let same_body = json!({
        "duplicate_test": true,
        "timestamp": "fixed-timestamp",
        "data": "same-for-all"
    });

    for i in 0..100 {
        let client = Arc::clone(&client);
        let semaphore = Arc::clone(&semaphore);
        let body = same_body.clone();
        let url = format!("{}/validate", base_url);
        
        let handle = tokio::spawn(async move {
            let _permit = semaphore.acquire().await.unwrap();
            
            let response = client
                .post(&url)
                .header("Content-Type", "application/json")
                .header("client", "duplicate-test-client")
                .json(&body)
                .send()
                .await;
                
            match response {
                Ok(resp) => (i, resp.status().as_u16()),
                Err(_) => (i, 500),
            }
        });
        
        handles.push(handle);
    }

    let mut results = vec![];
    for handle in handles {
        if let Ok(result) = handle.await {
            results.push(result);
        }
    }

    // Analizar resultados
    let successful = results.iter().filter(|(_, status)| *status == 200).count();
    let duplicates = results.iter().filter(|(_, status)| *status == 409).count();
    let errors = results.iter().filter(|(_, status)| *status != 200 && *status != 409).count();

    println!("📊 Resultados de detección de duplicados:");
    println!("   Exitosos (200): {}", successful);
    println!("   Duplicados (409): {}", duplicates);
    println!("   Errores: {}", errors);
    println!("   Total: {}", results.len());

    // Debería haber exactamente 1 exitoso y el resto duplicados
    assert_eq!(successful, 1, "Debería haber exactamente 1 request exitoso");
    assert!(duplicates >= 90, "Debería haber al menos 90 duplicados detectados");
}

#[tokio::test]
#[ignore]
async fn load_test_stress() {
    let base_url = "http://localhost:3000";
    let client = Arc::new(Client::new());
    
    println!("💪 Test de estrés - Alta concurrencia...");
    println!("📊 Configuración:");
    println!("   - Requests: 2000");
    println!("   - Concurrencia: 100");
    println!("   - Duración objetivo: < 30 segundos");
    println!();

    let start_time = Instant::now();
    let semaphore = Arc::new(Semaphore::new(100)); // Alta concurrencia
    let mut handles = vec![];

    for i in 0..2000 {
        let client = Arc::clone(&client);
        let semaphore = Arc::clone(&semaphore);
        let url = format!("{}/validate", base_url);
        
        let handle = tokio::spawn(async move {
            let _permit = semaphore.acquire().await.unwrap();
            
            let client_id = format!("stress-client-{}", i % 20);
            let request_start = Instant::now();
            
            let response = client
                .post(&url)
                .header("Content-Type", "application/json")
                .header("client", &client_id)
                .json(&json!({
                    "stress_test": true,
                    "request_id": i,
                    "random": rand::random::<u64>(),
                }))
                .send()
                .await;
                
            let duration = request_start.elapsed();
            
            match response {
                Ok(resp) => (resp.status().as_u16(), duration),
                Err(_) => (500, duration),
            }
        });
        
        handles.push(handle);
    }

    let mut successful = 0;
    let mut duplicates = 0;
    let mut errors = 0;
    let mut total_latency = Duration::ZERO;
    let mut max_latency = Duration::ZERO;
    let mut min_latency = Duration::from_secs(999);

    for handle in handles {
        if let Ok((status, duration)) = handle.await {
            total_latency += duration;
            max_latency = max_latency.max(duration);
            min_latency = min_latency.min(duration);
            
            match status {
                200 => successful += 1,
                409 => duplicates += 1,
                _ => errors += 1,
            }
        }
    }

    let total_duration = start_time.elapsed();
    let total_requests = successful + duplicates + errors;
    let avg_latency = total_latency / total_requests as u32;
    let rps = total_requests as f64 / total_duration.as_secs_f64();

    println!("📊 Resultados del test de estrés:");
    println!("   Tiempo total: {:.2}s", total_duration.as_secs_f64());
    println!("   Requests/segundo: {:.2}", rps);
    println!("   Exitosos: {} ({:.1}%)", successful, (successful as f64 / total_requests as f64) * 100.0);
    println!("   Duplicados: {} ({:.1}%)", duplicates, (duplicates as f64 / total_requests as f64) * 100.0);
    println!("   Errores: {} ({:.1}%)", errors, (errors as f64 / total_requests as f64) * 100.0);
    println!("   Latencia promedio: {:.2}ms", avg_latency.as_millis());
    println!("   Latencia mínima: {:.2}ms", min_latency.as_millis());
    println!("   Latencia máxima: {:.2}ms", max_latency.as_millis());

    // Verificaciones de rendimiento
    assert!(rps > 500.0, "Debería manejar al menos 500 RPS");
    assert!(avg_latency < Duration::from_millis(100), "Latencia promedio debería ser < 100ms");
    assert!(errors < total_requests / 10, "Errores deberían ser < 10%");
}

// Estructuras auxiliares
#[derive(Debug)]
struct RequestResult {
    request_id: usize,
    status_code: u16,
    duration: Duration,
    success: bool,
    is_duplicate: bool,
}

struct LoadTestStats {
    results: Vec<RequestResult>,
    errors: usize,
}

impl LoadTestStats {
    fn new() -> Self {
        Self {
            results: Vec::new(),
            errors: 0,
        }
    }

    fn add_result(&mut self, result: RequestResult) {
        self.results.push(result);
    }

    fn print_results(&self, total_duration: Duration) {
        let total_requests = self.results.len();
        let successful = self.results.iter().filter(|r| r.success && !r.is_duplicate).count();
        let duplicates = self.results.iter().filter(|r| r.is_duplicate).count();
        let failed = self.results.iter().filter(|r| !r.success).count();
        
        let mut durations: Vec<Duration> = self.results.iter().map(|r| r.duration).collect();
        durations.sort();
        
        let avg_duration = durations.iter().sum::<Duration>() / durations.len() as u32;
        let min_duration = durations.first().copied().unwrap_or_default();
        let max_duration = durations.last().copied().unwrap_or_default();
        
        // Percentiles
        let p50 = durations.get(durations.len() / 2).copied().unwrap_or_default();
        let p90 = durations.get((durations.len() * 90) / 100).copied().unwrap_or_default();
        let p95 = durations.get((durations.len() * 95) / 100).copied().unwrap_or_default();
        let p99 = durations.get((durations.len() * 99) / 100).copied().unwrap_or_default();
        
        let rps = total_requests as f64 / total_duration.as_secs_f64();

        println!("\n🎯 RESULTADOS FINALES DEL TEST DE CARGA");
        println!("{}", "=".repeat(50));
        println!("📊 Requests:");
        println!("   Total enviados: {}", total_requests);
        println!("   Exitosos (200): {} ({:.1}%)", successful, (successful as f64 / total_requests as f64) * 100.0);
        println!("   Duplicados (409): {} ({:.1}%)", duplicates, (duplicates as f64 / total_requests as f64) * 100.0);
        println!("   Fallidos: {} ({:.1}%)", failed, (failed as f64 / total_requests as f64) * 100.0);
        println!("   Errores de conexión: {}", self.errors);
        
        println!("\n⚡ Rendimiento:");
        println!("   Tiempo total: {:.2}s", total_duration.as_secs_f64());
        println!("   Requests/segundo: {:.2}", rps);
        println!("   Latencia promedio: {:.2}ms", avg_duration.as_millis());
        println!("   Latencia mínima: {:.2}ms", min_duration.as_millis());
        println!("   Latencia máxima: {:.2}ms", max_duration.as_millis());
        
        println!("\n📈 Percentiles:");
        println!("   p50 (mediana): {:.2}ms", p50.as_millis());
        println!("   p90: {:.2}ms", p90.as_millis());
        println!("   p95: {:.2}ms", p95.as_millis());
        println!("   p99: {:.2}ms", p99.as_millis());

        // Evaluación de rendimiento
        println!("\n🏆 Evaluación:");
        if rps > 1000.0 {
            println!("   ✅ Excelente throughput (>1000 RPS)");
        } else if rps > 500.0 {
            println!("   ✅ Buen throughput (>500 RPS)");
        } else {
            println!("   ⚠️  Throughput bajo (<500 RPS)");
        }

        if avg_duration < Duration::from_millis(50) {
            println!("   ✅ Excelente latencia (<50ms)");
        } else if avg_duration < Duration::from_millis(100) {
            println!("   ✅ Buena latencia (<100ms)");
        } else {
            println!("   ⚠️  Latencia alta (>100ms)");
        }

        let error_rate = (failed + self.errors) as f64 / (total_requests + self.errors) as f64;
        if error_rate < 0.01 {
            println!("   ✅ Excelente confiabilidad (<1% errores)");
        } else if error_rate < 0.05 {
            println!("   ✅ Buena confiabilidad (<5% errores)");
        } else {
            println!("   ⚠️  Alta tasa de errores (>5%)");
        }
    }
}