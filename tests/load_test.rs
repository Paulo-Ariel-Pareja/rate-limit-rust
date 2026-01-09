use reqwest::Client;
use serde_json::json;
use std::time::{Duration, Instant};
use tokio::time::sleep;

#[tokio::test]
#[ignore] // Usar --ignored para ejecutar este test
async fn load_test_basic() {
    let client = Client::new();
    let base_url = "http://localhost:3000";
    
    println!("🚀 Iniciando test de carga básico...");
    
    let start = Instant::now();
    let mut successful = 0;
    let mut duplicates = 0;
    let mut errors = 0;
    
    // Enviar 100 requests concurrentes
    let mut handles = vec![];
    
    for i in 0..100 {
        let client = client.clone();
        let url = format!("{}/validate", base_url);
        
        let handle = tokio::spawn(async move {
            let response = client
                .post(&url)
                .header("Content-Type", "application/json")
                .header("client", format!("load-test-{}", i % 10)) // 10 clientes diferentes
                .json(&json!({"request_id": i, "data": "test", "timestamp": chrono::Utc::now().timestamp()}))
                .send()
                .await;
                
            match response {
                Ok(resp) => resp.status().as_u16(),
                Err(_) => 500,
            }
        });
        
        handles.push(handle);
    }
    
    // Esperar todos los resultados
    for handle in handles {
        match handle.await.unwrap() {
            200 => successful += 1,
            409 => duplicates += 1,
            _ => errors += 1,
        }
    }
    
    let duration = start.elapsed();
    
    println!("📊 Resultados del test de carga:");
    println!("   Tiempo total: {:?}", duration);
    println!("   Exitosos: {}", successful);
    println!("   Duplicados: {}", duplicates);
    println!("   Errores: {}", errors);
    println!("   Requests/seg: {:.2}", 100.0 / duration.as_secs_f64());
    
    // Verificar que al menos algunos requests fueron exitosos
    assert!(successful > 0, "Debería haber al menos algunos requests exitosos");
}

#[tokio::test]
#[ignore]
async fn load_test_duplicate_detection() {
    let client = Client::new();
    let base_url = "http://localhost:3000";
    
    println!("🔍 Test de detección de duplicados...");
    
    // Enviar el mismo request múltiples veces
    let mut handles = vec![];
    
    for i in 0..10 {
        let client = client.clone();
        let url = format!("{}/validate", base_url);
        
        let handle = tokio::spawn(async move {
            let response = client
                .post(&url)
                .header("Content-Type", "application/json")
                .header("client", "duplicate-test-client")
                .json(&json!({"same": "data", "for": "all"}))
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
        results.push(handle.await.unwrap());
    }
    
    // Ordenar por índice para ver el orden
    results.sort_by_key(|&(i, _)| i);
    
    let successful = results.iter().filter(|(_, status)| *status == 200).count();
    let duplicates = results.iter().filter(|(_, status)| *status == 409).count();
    
    println!("   Exitosos: {}", successful);
    println!("   Duplicados: {}", duplicates);
    
    // Debería haber exactamente 1 exitoso y el resto duplicados
    assert_eq!(successful, 1, "Debería haber exactamente 1 request exitoso");
    assert_eq!(duplicates, 9, "Debería haber 9 requests duplicados");
}

#[tokio::test]
#[ignore]
async fn load_test_ttl_expiration() {
    let client = Client::new();
    let base_url = "http://localhost:3000";
    
    println!("⏰ Test de expiración TTL...");
    
    // Primer request
    let response1 = client
        .post(&format!("{}/validate", base_url))
        .header("Content-Type", "application/json")
        .header("client", "ttl-test-client")
        .json(&json!({"ttl": "test"}))
        .send()
        .await
        .unwrap();
    
    println!("   Primer request: {}", response1.status());
    assert_eq!(response1.status(), 200);
    
    // Segundo request inmediato (debería ser duplicado)
    let response2 = client
        .post(&format!("{}/validate", base_url))
        .header("Content-Type", "application/json")
        .header("client", "ttl-test-client")
        .json(&json!({"ttl": "test"}))
        .send()
        .await
        .unwrap();
    
    println!("   Segundo request (inmediato): {}", response2.status());
    assert_eq!(response2.status(), 409);
    
    // Esperar que expire el TTL (2 segundos + margen)
    println!("   Esperando expiración del TTL...");
    sleep(Duration::from_secs(3)).await;
    
    // Tercer request después del TTL (debería ser exitoso)
    let response3 = client
        .post(&format!("{}/validate", base_url))
        .header("Content-Type", "application/json")
        .header("client", "ttl-test-client")
        .json(&json!({"ttl": "test"}))
        .send()
        .await
        .unwrap();
    
    println!("   Tercer request (después del TTL): {}", response3.status());
    assert_eq!(response3.status(), 200);
}