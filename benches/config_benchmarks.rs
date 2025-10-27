use criterion::{black_box, criterion_group, criterion_main, Criterion};
use config_abstraction_bench::{trait_approach, enum_approach};

const JSON_DATA: &str = r#"
{
    "api_key": "ABC-123-DEF-456",
    "timeout": 30,
    "debug": true,
    "retries": 3,
    "hosts": ["api1.example.com", "api2.example.com"],
    "database": {
        "host": "localhost",
        "port": 5432
    }
}"#;

const TOML_DATA: &str = r#"
api_key = "ABC-123-DEF-456"
timeout = 30
debug = true
retries = 3
hosts = ["api1.example.com", "api2.example.com"]

[database]
host = "localhost"
port = 5432
"#;

fn trait_approach_benchmark(c: &mut Criterion) {
    let json_provider = trait_approach::JsonConfigProvider::new(JSON_DATA).unwrap();
    let toml_provider = trait_approach::TomlConfigProvider::new();

    let mut group = c.benchmark_group("Trait Approach");

    group.bench_function("JSON Provider", |b| {
        b.iter(|| {
            black_box(trait_approach::run_application_with_trait(&json_provider));
        });
    });

    group.bench_function("TOML Provider", |b| {
        b.iter(|| {
            black_box(trait_approach::run_application_with_trait(&toml_provider));
        });
    });

    group.finish();
}

fn enum_approach_benchmark(c: &mut Criterion) {
    let enum_config_json = enum_approach::parse_json(JSON_DATA).unwrap();
    let enum_config_toml = enum_approach::parse_toml(TOML_DATA).unwrap();

    let mut group = c.benchmark_group("Enum Approach");

    group.bench_function("JSON", |b| {
        b.iter(|| {
            black_box(enum_approach::run_application_with_enum(&enum_config_json));
        });
    });

    group.bench_function("TOML", |b| {
        b.iter(|| {
            black_box(enum_approach::run_application_with_enum(&enum_config_toml));
        });
    });

    group.finish();
}

fn mixed_workload_benchmark(c: &mut Criterion) {
    let json_provider = trait_approach::JsonConfigProvider::new(JSON_DATA).unwrap();
    let enum_config_json = enum_approach::parse_json(JSON_DATA).unwrap();
    let enum_config_toml = enum_approach::parse_toml(TOML_DATA).unwrap();

    let mut group = c.benchmark_group("Mixed Workload");

    group.bench_function("Trait - Multiple Accesses", |b| {
        b.iter(|| {
            for _ in 0..100 {
                black_box(trait_approach::run_application_with_trait(&json_provider));
            }
        });
    });

    group.bench_function("Enum JSON - Multiple Accesses", |b| {
        b.iter(|| {
            for _ in 0..100 {
                black_box(enum_approach::run_application_with_enum(&enum_config_json));
            }
        });
    });

    group.bench_function("Enum TOML - Multiple Accesses", |b| {
        b.iter(|| {
            for _ in 0..100 {
                black_box(enum_approach::run_application_with_enum(&enum_config_toml));
            }
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    trait_approach_benchmark,
    enum_approach_benchmark,
    mixed_workload_benchmark
);
criterion_main!(benches);
