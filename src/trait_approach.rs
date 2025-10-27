use std::collections::HashMap;

// A abordagem com abstraction-heavy
pub trait ConfigProvider {
    fn get_string(&self, key: &str) -> Option<String>;
    fn get_int(&self, key: &str) -> Option<i64>;
    fn get_bool(&self, key: &str) -> Option<bool>;
    fn get_array(&self, key: &str) -> Option<Vec<String>>;
    // Notem como precisamos adicionar métodos para cada tipo
}

// Implementação para JSON
pub struct JsonConfigProvider {
    data: HashMap<String, serde_json::Value>,
}

impl JsonConfigProvider {
    pub fn new(json_str: &str) -> Result<Self, serde_json::Error> {
        let data: HashMap<String, serde_json::Value> = serde_json::from_str(json_str)?;
        Ok(Self { data })
    }
}

impl ConfigProvider for JsonConfigProvider {
    fn get_string(&self, key: &str) -> Option<String> {
        self.data.get(key).and_then(|v| v.as_str()).map(String::from)
    }

    fn get_int(&self, key: &str) -> Option<i64> {
        self.data.get(key).and_then(|v| v.as_i64())
    }

    fn get_bool(&self, key: &str) -> Option<bool> {
        self.data.get(key).and_then(|v| v.as_bool())
    }

    fn get_array(&self, key: &str) -> Option<Vec<String>> {
        self.data.get(key).and_then(|v| {
            v.as_array().map(|arr| {
                arr.iter()
                    .filter_map(|item| item.as_str().map(String::from))
                    .collect()
            })
        })
    }
}

// Implementação simulada para TOML (apenas para demonstração)
pub struct TomlConfigProvider {
    data: HashMap<String, String>,
}

impl TomlConfigProvider {
    pub fn new() -> Self {
        let mut data = HashMap::new();
        data.insert("api_key".to_string(), "ABC-123".to_string());
        data.insert("timeout".to_string(), "30".to_string());
        data.insert("debug".to_string(), "true".to_string());
        Self { data }
    }
}

impl ConfigProvider for TomlConfigProvider {
    fn get_string(&self, key: &str) -> Option<String> {
        self.data.get(key).cloned()
    }

    fn get_int(&self, key: &str) -> Option<i64> {
        self.data.get(key).and_then(|v| v.parse().ok())
    }

    fn get_bool(&self, key: &str) -> Option<bool> {
        self.data.get(key).and_then(|v| v.parse().ok())
    }

    fn get_array(&self, key: &str) -> Option<Vec<String>> {
        self.data.get(key).map(|v| vec![v.clone()])
    }
}

// Função de aplicação que usa o trait
pub fn run_application_with_trait(config: &dyn ConfigProvider) -> u64 {
    let mut result = 0;

    if let Some(api_key) = config.get_string("api_key") {
        result += api_key.len() as u64;
    }

    if let Some(timeout) = config.get_int("timeout") {
        result += timeout as u64;
    }

    if let Some(debug) = config.get_bool("debug") {
        result += if debug { 1 } else { 0 };
    }

    if let Some(hosts) = config.get_array("hosts") {
        result += hosts.len() as u64;
    }

    result
}
