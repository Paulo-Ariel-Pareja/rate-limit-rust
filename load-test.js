#!/usr/bin/env node

const https = require('https');
const http = require('http');
const { performance } = require('perf_hooks');

// Configuración por defecto
const config = {
    url: process.env.URL || 'http://localhost:3000',
    concurrent: parseInt(process.env.CONCURRENT) || 20,
    total: parseInt(process.env.TOTAL) || 500,
    clients: parseInt(process.env.CLIENTS) || 10,
    duration: parseInt(process.env.DURATION) || 0, // 0 = usar total en lugar de duración
    rampUp: parseInt(process.env.RAMP_UP) || 0, // segundos para aumentar carga gradualmente
};

// Parsear argumentos de línea de comandos
process.argv.slice(2).forEach(arg => {
    const [key, value] = arg.split('=');
    switch(key) {
        case '--concurrent': config.concurrent = parseInt(value); break;
        case '--total': config.total = parseInt(value); break;
        case '--url': config.url = value; break;
        case '--clients': config.clients = parseInt(value); break;
        case '--duration': config.duration = parseInt(value); break;
        case '--ramp': config.rampUp = parseInt(value); break;
    }
});

console.log('🚀 Iniciando test de carga avanzado...');
console.log('📊 Configuración:');
console.log(`   URL: ${config.url}`);
console.log(`   Requests totales: ${config.total}`);
console.log(`   Concurrencia: ${config.concurrent}`);
console.log(`   Clientes únicos: ${config.clients}`);
if (config.rampUp > 0) {
    console.log(`   Ramp-up: ${config.rampUp} segundos`);
}
console.log('');

class LoadTester {
    constructor(config) {
        this.config = config;
        this.results = [];
        this.startTime = performance.now();
        this.requestsSent = 0;
        this.activeRequests = 0;
        this.completed = false;
    }

    async makeRequest(requestId) {
        const clientId = `load-test-client-${requestId % this.config.clients}`;
        const body = JSON.stringify({
            request_id: requestId,
            timestamp: new Date().toISOString(),
            data: `load-test-data-${requestId}`,
            batch: Math.floor(requestId / 100),
            random: Math.random()
        });

        const options = {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
                'client': clientId,
                'Content-Length': Buffer.byteLength(body)
            }
        };

        const url = new URL(`${this.config.url}/validate`);
        const client = url.protocol === 'https:' ? https : http;
        
        return new Promise((resolve) => {
            const requestStart = performance.now();
            this.activeRequests++;

            const req = client.request(url, options, (res) => {
                let data = '';
                res.on('data', chunk => data += chunk);
                res.on('end', () => {
                    const duration = performance.now() - requestStart;
                    this.activeRequests--;
                    
                    resolve({
                        requestId,
                        statusCode: res.statusCode,
                        duration,
                        success: res.statusCode === 200 || res.statusCode === 409,
                        isDuplicate: res.statusCode === 409,
                        timestamp: performance.now() - this.startTime
                    });
                });
            });

            req.on('error', (err) => {
                const duration = performance.now() - requestStart;
                this.activeRequests--;
                
                resolve({
                    requestId,
                    statusCode: 0,
                    duration,
                    success: false,
                    isDuplicate: false,
                    error: err.message,
                    timestamp: performance.now() - this.startTime
                });
            });

            req.write(body);
            req.end();
        });
    }

    async runTest() {
        const semaphore = new Semaphore(this.config.concurrent);
        const promises = [];

        // Función para mostrar progreso
        const showProgress = () => {
            const elapsed = (performance.now() - this.startTime) / 1000;
            const rps = this.results.length / elapsed;
            const successful = this.results.filter(r => r.success && !r.isDuplicate).length;
            const duplicates = this.results.filter(r => r.isDuplicate).length;
            const errors = this.results.filter(r => !r.success).length;
            
            process.stdout.write(`\r📊 Progreso: ${this.results.length}/${this.config.total} | ` +
                `${rps.toFixed(1)} req/s | ` +
                `Exitosos: ${successful} | Duplicados: ${duplicates} | Errores: ${errors} | ` +
                `Activos: ${this.activeRequests}`);
        };

        const progressInterval = setInterval(showProgress, 1000);

        // Enviar requests
        for (let i = 0; i < this.config.total; i++) {
            // Ramp-up gradual
            if (this.config.rampUp > 0) {
                const delay = (this.config.rampUp * 1000 * i) / this.config.total;
                await new Promise(resolve => setTimeout(resolve, delay / this.config.concurrent));
            }

            const promise = semaphore.acquire().then(async (release) => {
                try {
                    const result = await this.makeRequest(i);
                    this.results.push(result);
                    return result;
                } finally {
                    release();
                }
            });

            promises.push(promise);
            this.requestsSent++;
        }

        // Esperar todos los requests
        await Promise.all(promises);
        clearInterval(progressInterval);
        
        console.log('\n'); // Nueva línea después del progreso
        this.printResults();
    }

    printResults() {
        const totalDuration = (performance.now() - this.startTime) / 1000;
        const successful = this.results.filter(r => r.success && !r.isDuplicate).length;
        const duplicates = this.results.filter(r => r.isDuplicate).length;
        const errors = this.results.filter(r => !r.success).length;
        
        const durations = this.results.map(r => r.duration).sort((a, b) => a - b);
        const avgDuration = durations.reduce((a, b) => a + b, 0) / durations.length;
        const minDuration = Math.min(...durations);
        const maxDuration = Math.max(...durations);
        
        // Percentiles
        const p50 = durations[Math.floor(durations.length * 0.5)];
        const p90 = durations[Math.floor(durations.length * 0.9)];
        const p95 = durations[Math.floor(durations.length * 0.95)];
        const p99 = durations[Math.floor(durations.length * 0.99)];
        
        const rps = this.results.length / totalDuration;

        console.log('\n🎯 RESULTADOS FINALES DEL TEST DE CARGA');
        console.log('='.repeat(50));
        
        console.log('\n📊 Requests:');
        console.log(`   Total enviados: ${this.results.length}`);
        console.log(`   Exitosos (200): ${successful} (${(successful / this.results.length * 100).toFixed(1)}%)`);
        console.log(`   Duplicados (409): ${duplicates} (${(duplicates / this.results.length * 100).toFixed(1)}%)`);
        console.log(`   Errores: ${errors} (${(errors / this.results.length * 100).toFixed(1)}%)`);
        
        console.log('\n⚡ Rendimiento:');
        console.log(`   Tiempo total: ${totalDuration.toFixed(2)}s`);
        console.log(`   Requests/segundo: ${rps.toFixed(2)}`);
        console.log(`   Latencia promedio: ${avgDuration.toFixed(2)}ms`);
        console.log(`   Latencia mínima: ${minDuration.toFixed(2)}ms`);
        console.log(`   Latencia máxima: ${maxDuration.toFixed(2)}ms`);
        
        console.log('\n📈 Percentiles:');
        console.log(`   p50 (mediana): ${p50.toFixed(2)}ms`);
        console.log(`   p90: ${p90.toFixed(2)}ms`);
        console.log(`   p95: ${p95.toFixed(2)}ms`);
        console.log(`   p99: ${p99.toFixed(2)}ms`);

        // Evaluación
        console.log('\n🏆 Evaluación:');
        if (rps > 1000) {
            console.log('   ✅ Excelente throughput (>1000 RPS)');
        } else if (rps > 500) {
            console.log('   ✅ Muy buen throughput (>500 RPS)');
        } else if (rps > 200) {
            console.log('   ✅ Buen throughput (>200 RPS)');
        } else {
            console.log('   ⚠️  Throughput bajo (<200 RPS)');
        }

        if (avgDuration < 50) {
            console.log('   ✅ Excelente latencia (<50ms)');
        } else if (avgDuration < 100) {
            console.log('   ✅ Buena latencia (<100ms)');
        } else if (avgDuration < 200) {
            console.log('   ✅ Latencia aceptable (<200ms)');
        } else {
            console.log('   ⚠️  Latencia alta (>200ms)');
        }

        const errorRate = errors / this.results.length;
        if (errorRate < 0.01) {
            console.log('   ✅ Excelente confiabilidad (<1% errores)');
        } else if (errorRate < 0.05) {
            console.log('   ✅ Buena confiabilidad (<5% errores)');
        } else {
            console.log('   ⚠️  Alta tasa de errores (>5%)');
        }

        // Análisis de throughput a lo largo del tiempo
        this.analyzePerformanceOverTime();
    }

    analyzePerformanceOverTime() {
        const buckets = 10; // Dividir en 10 intervalos
        const bucketSize = (performance.now() - this.startTime) / buckets;
        const bucketStats = Array(buckets).fill(0).map(() => ({ count: 0, totalDuration: 0 }));

        this.results.forEach(result => {
            const bucketIndex = Math.min(Math.floor(result.timestamp / bucketSize), buckets - 1);
            bucketStats[bucketIndex].count++;
            bucketStats[bucketIndex].totalDuration += result.duration;
        });

        console.log('\n📊 Rendimiento a lo largo del tiempo:');
        bucketStats.forEach((bucket, index) => {
            if (bucket.count > 0) {
                const avgLatency = bucket.totalDuration / bucket.count;
                const rps = bucket.count / (bucketSize / 1000);
                console.log(`   Intervalo ${index + 1}: ${rps.toFixed(1)} RPS, ${avgLatency.toFixed(1)}ms avg`);
            }
        });
    }
}

// Semáforo para controlar concurrencia
class Semaphore {
    constructor(max) {
        this.max = max;
        this.current = 0;
        this.queue = [];
    }

    acquire() {
        return new Promise((resolve) => {
            if (this.current < this.max) {
                this.current++;
                resolve(() => this.release());
            } else {
                this.queue.push(() => {
                    this.current++;
                    resolve(() => this.release());
                });
            }
        });
    }

    release() {
        this.current--;
        if (this.queue.length > 0) {
            const next = this.queue.shift();
            next();
        }
    }
}

// Ejecutar test
const tester = new LoadTester(config);
tester.runTest().catch(console.error);