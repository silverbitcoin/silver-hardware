//! Benchmarks for hardware wallet support

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use silver_hardware::*;

fn bench_device_scan(c: &mut Criterion) {
    c.bench_function("device_scan", |b| {
        b.iter(|| {
            let manager = HardwareWalletManager::new().unwrap();
            manager.scan_devices()
        });
    });
}

fn bench_key_derivation(c: &mut Criterion) {
    c.bench_function("key_derivation", |b| {
        b.iter(|| {
            let mut key_manager = KeyManager::new();
            key_manager.derive_key(
                black_box("m/44'/0'/0'"),
                black_box(0),
                KeyType::Secp256k1,
            )
        });
    });
}

criterion_group!(benches, bench_device_scan, bench_key_derivation);
criterion_main!(benches);
