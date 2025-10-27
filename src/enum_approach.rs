use std::collections::BTreeMap;

// A abordagem data-oriented
#[derive(Debug, Clone)]
pub enum ConfigValue {
    String(String),
    Integer(i64),
    #[allow(dead_code)]
    Float(f64),
    Boolean(bool),
    Array(Vec<ConfigValue>),
    Table(BTreeMap<String, ConfigValue>),
}

impl ConfigValue {
    // Helper functions para acessar dados
    pub fn as_table(&self) -> Option<&BTreeMap<String, ConfigValue>> {
        match self {
            ConfigValue::Table(table) => Some(table),
            _ => None,
        }
    }
}

// Funções auxiliares genéricas com lifetimes explícitos
pub fn get_string<'a>(config: &'a ConfigValue, key: &str) -> Option<&'a str> {
    config.as_table()
        .and_then(|table| table.get(key))
        .and_then(|value| {
            if let ConfigValue::String(s) = value {
                Some(s.as_str())
            } else {
                None
            }
        })
}

pub fn get_int(config: &ConfigValue, key: &str) -> Option<i64> {
    config.as_table()
        .and_then(|table| table.get(key))
        .and_then(|value| {
            if let ConfigValue::Integer(i) = value {
                Some(*i)
            } else {
                None
            }
        })
}

pub fn get_bool(config: &ConfigValue, key: &str) -> Option<bool> {
    config.as_table()
        .and_then(|table| table.get(key))
        .and_then(|value| {
            if let ConfigValue::Boolean(b) = value {
                Some(*b)
            } else {
                None
            }
        })
}

pub fn get_array<'a>(config: &'a ConfigValue, key: &str) -> Option<&'a Vec<ConfigValue>> {
    config.as_table()
        .and_then(|table| table.get(key))
        .and_then(|value| {
            if let ConfigValue::Array(arr) = value {
                Some(arr)
            } else {
                None
            }
        })
}

// Parsing de JSON para estrutura genérica
pub fn parse_json(json_str: &str) -> Result<ConfigValue, serde_json::Error> {
    let value: serde_json::Value = serde_json::from_str(json_str)?;
    Ok(convert_json_value(value))
}

// Parsing de TOML para estrutura genérica
pub fn parse_toml(toml_str: &str) -> Result<ConfigValue, toml::de::Error> {
    let value: toml::Value = toml::from_str(toml_str)?;
    Ok(convert_toml_value(value))
}

fn convert_json_value(value: serde_json::Value) -> ConfigValue {
    match value {
        serde_json::Value::String(s) => ConfigValue::String(s),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                ConfigValue::Integer(i)
            } else if let Some(f) = n.as_f64() {
                ConfigValue::Float(f)
            } else {
                ConfigValue::String(n.to_string())
            }
        }
        serde_json::Value::Bool(b) => ConfigValue::Boolean(b),
        serde_json::Value::Array(arr) => {
            ConfigValue::Array(arr.into_iter().map(convert_json_value).collect())
        }
        serde_json::Value::Object(obj) => {
            let table: BTreeMap<String, ConfigValue> = obj
                .into_iter()
                .map(|(k, v)| (k, convert_json_value(v)))
                .collect();
            ConfigValue::Table(table)
        }
        serde_json::Value::Null => ConfigValue::String("null".to_string()),
    }
}

fn convert_toml_value(value: toml::Value) -> ConfigValue {
    match value {
        toml::Value::String(s) => ConfigValue::String(s),
        toml::Value::Integer(i) => ConfigValue::Integer(i),
        toml::Value::Float(f) => ConfigValue::Float(f),
        toml::Value::Boolean(b) => ConfigValue::Boolean(b),
        toml::Value::Array(arr) => {
            ConfigValue::Array(arr.into_iter().map(convert_toml_value).collect())
        }
        toml::Value::Table(table) => {
            let converted_table: BTreeMap<String, ConfigValue> = table
                .into_iter()
                .map(|(k, v)| (k, convert_toml_value(v)))
                .collect();
            ConfigValue::Table(converted_table)
        }
        toml::Value::Datetime(dt) => ConfigValue::String(dt.to_string()),
    }
}

// Função de aplicação que usa a estrutura de dados diretamente
pub fn run_application_with_enum(config: &ConfigValue) -> u64 {
    let mut result = 0;

    if let Some(api_key) = get_string(config, "api_key") {
        result += api_key.len() as u64;
    }

    if let Some(timeout) = get_int(config, "timeout") {
        result += timeout as u64;
    }

    if let Some(debug) = get_bool(config, "debug") {
        result += if debug { 1 } else { 0 };
    }

    if let Some(hosts) = get_array(config, "hosts") {
        result += hosts.len() as u64;
    }

    result
}
