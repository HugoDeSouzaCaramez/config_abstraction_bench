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

fn main() {
    println!("Config Abstraction Benchmark");
    println!("============================");

    // Teste com abordagem de traits
    println!("\n=== Abordagem com Traits ===");

    let json_provider = trait_approach::JsonConfigProvider::new(JSON_DATA)
        .expect("Failed to parse JSON");

    let trait_json_result = trait_approach::run_application_with_trait(&json_provider);
    println!("Trait + JSON result: {}", trait_json_result);

    let toml_provider = trait_approach::TomlConfigProvider::new();
    let trait_toml_result = trait_approach::run_application_with_trait(&toml_provider);
    println!("Trait + TOML result: {}", trait_toml_result);

    // Teste com abordagem de enum
    println!("\n=== Abordagem com Enum (Data-Oriented) ===");

    let enum_config_json = enum_approach::parse_json(JSON_DATA)
        .expect("Failed to parse JSON");

    let enum_json_result = enum_approach::run_application_with_enum(&enum_config_json);
    println!("Enum + JSON result: {}", enum_json_result);

    let enum_config_toml = enum_approach::parse_toml(TOML_DATA)
        .expect("Failed to parse TOML");

    let enum_toml_result = enum_approach::run_application_with_enum(&enum_config_toml);
    println!("Enum + TOML result: {}", enum_toml_result);

    println!("\nRun 'cargo bench' to see detailed performance comparisons!");
}
