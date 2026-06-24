// CLAUDE.md §4 — Data / Code format conversion.
// JSON ↔ CSV / YAML / TOML / XML + Base64 encode/decode.
// Uses serde_json::Value as intermediate representation.

use std::path::Path;
use tauri::AppHandle;
use base64::Engine;

use crate::commands::{ConvertOptions, ConvertResult, ConvertError};
use crate::utils::file::{ensure_parent_dir, temp_output_path, atomic_copy};
use crate::utils::progress::emit_progress;

/// Max file size: 500 MB (CLAUDE.md §8).
const MAX_FILE_SIZE: u64 = 500 * 1024 * 1024;

/// Data format extensions (lowercase, without dot).
const DATA_FORMATS: &[&str] = &["json", "csv", "yaml", "yml", "toml", "xml"];

/// Base64 format extensions.
const BASE64_FORMATS: &[&str] = &["base64", "b64"];

/// Convert a data/code file.
/// CLAUDE.md §8 — validate first, write to temp, atomic copy on success.
pub async fn convert(
    app: &AppHandle,
    job_id: &str,
    input_path: &Path,
    output_path: &Path,
    options: &ConvertOptions,
) -> Result<ConvertResult, ConvertError> {
    let start = std::time::Instant::now();

    // 1. Validate input exists
    if !input_path.exists() {
        return Err(ConvertError::io_error(format!(
            "Input file not found: {}", input_path.display()
        )));
    }

    // 2. Check file size
    let metadata = std::fs::metadata(input_path)
        .map_err(|e| ConvertError::io_error(format!("Failed to read metadata: {}", e)))?;
    if metadata.len() > MAX_FILE_SIZE {
        return Err(ConvertError::file_too_large(format!(
            "File size {} MB exceeds 500 MB limit", metadata.len() / 1024 / 1024
        )));
    }

    // 3. Determine formats
    let input_ext = input_path.extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    let target_ext = options.target_format.to_lowercase();

    let is_base64_input = BASE64_FORMATS.contains(&input_ext.as_str());
    let is_base64_output = BASE64_FORMATS.contains(&target_ext.as_str());
    let is_data_input = DATA_FORMATS.contains(&input_ext.as_str());
    let is_data_output = DATA_FORMATS.contains(&target_ext.as_str());

    // 4. Validate support matrix
    if is_base64_output {
        // Encoding: any input → base64
    } else if is_base64_input {
        // Decoding: base64 → any (bytes written as-is)
    } else if is_data_input && is_data_output {
        // Data ↔ Data conversion
    } else {
        return Err(ConvertError::unsupported_format(
            format!("Unsupported data conversion: {} → {}", input_ext, target_ext)
        ));
    }

    // 5. Create temp output path
    let temp_path = temp_output_path(input_path, &target_ext)?;

    // 6. Emit 0% — Reading
    emit_progress(app, job_id, 0, "Reading");

    // 7. Perform conversion
    if is_base64_output {
        // Base64 encode: read bytes, encode, write text
        let input_bytes = std::fs::read(input_path)
            .map_err(|e| ConvertError::io_error(format!("Failed to read input: {}", e)))?;
        let encoded = base64::engine::general_purpose::STANDARD.encode(&input_bytes);
        ensure_parent_dir(&temp_path)?;
        std::fs::write(&temp_path, encoded)
            .map_err(|e| ConvertError::io_error(format!("Failed to write base64: {}", e)))?;
    } else if is_base64_input {
        // Base64 decode: read text, decode, write bytes
        let input_str = std::fs::read_to_string(input_path)
            .map_err(|e| ConvertError::io_error(format!("Failed to read base64 input: {}", e)))?;
        let decoded = base64::engine::general_purpose::STANDARD.decode(input_str.trim())
            .map_err(|e| ConvertError::conversion_failed(format!("Invalid base64 data: {}", e)))?;
        ensure_parent_dir(&temp_path)?;
        std::fs::write(&temp_path, decoded)
            .map_err(|e| ConvertError::io_error(format!("Failed to write decoded data: {}", e)))?;
    } else {
        // Data ↔ Data: parse input to Value, serialize to target
        let content = std::fs::read_to_string(input_path)
            .map_err(|e| ConvertError::io_error(format!("Failed to read input file: {}", e)))?;

        let value = parse_to_value(&input_ext, &content)?;

        // 8. Emit 50% — Converting
        emit_progress(app, job_id, 50, "Converting");

        let output_bytes = serialize_from_value(&target_ext, &value, options)?;
        ensure_parent_dir(&temp_path)?;
        std::fs::write(&temp_path, output_bytes)
            .map_err(|e| ConvertError::io_error(format!("Failed to write output: {}", e)))?;
    }

    // 9. Emit 100% — Writing
    emit_progress(app, job_id, 100, "Writing");
    atomic_copy(&temp_path, output_path)?;

    // 10. Clean up temp file
    let _ = std::fs::remove_file(&temp_path);

    let duration_ms = start.elapsed().as_millis() as u64;

    Ok(ConvertResult {
        output_path: output_path.to_string_lossy().to_string(),
        duration_ms,
    })
}

/// Parse input content to serde_json::Value based on format extension.
fn parse_to_value(ext: &str, content: &str) -> Result<serde_json::Value, ConvertError> {
    match ext {
        "json" => serde_json::from_str(content)
            .map_err(|e| ConvertError::conversion_failed(format!("JSON parse error: {}", e))),
        "yaml" | "yml" => serde_yaml::from_str(content)
            .map_err(|e| ConvertError::conversion_failed(format!("YAML parse error: {}", e))),
        "toml" => toml::from_str::<serde_json::Value>(content)
            .map_err(|e| ConvertError::conversion_failed(format!("TOML parse error: {}", e))),
        "xml" => quick_xml::de::from_str::<serde_json::Value>(content)
            .map_err(|e| ConvertError::conversion_failed(format!("XML parse error: {}", e))),
        "csv" => csv_to_json(content),
        _ => Err(ConvertError::unsupported_format(
            format!("Unsupported data input format: {}", ext)
        )),
    }
}

/// Serialize serde_json::Value to target format bytes.
fn serialize_from_value(
    ext: &str,
    value: &serde_json::Value,
    options: &ConvertOptions,
) -> Result<Vec<u8>, ConvertError> {
    match ext {
        "json" => {
            let minify = options.extra_params.as_ref()
                .and_then(|p| p.get("operation"))
                .map(|v| v == "minify")
                .unwrap_or(false);
            let json_str = if minify {
                serde_json::to_string(value)
            } else {
                serde_json::to_string_pretty(value)
            }.map_err(|e| ConvertError::conversion_failed(format!("JSON serialize error: {}", e)))?;
            Ok(json_str.into_bytes())
        }
        "yaml" | "yml" => {
            serde_yaml::to_string(value)
                .map_err(|e| ConvertError::conversion_failed(format!("YAML serialize error: {}", e)))
                .map(|s| s.into_bytes())
        }
        "toml" => {
            toml::to_string_pretty(value)
                .map_err(|e| ConvertError::conversion_failed(format!("TOML serialize error: {}", e)))
                .map(|s| s.into_bytes())
        }
        "xml" => {
            let xml_inner = value_to_xml(value, "data");
            Ok(xml_inner.into_bytes())
        }
        "csv" => {
            json_to_csv(value)
        }
        _ => Err(ConvertError::unsupported_format(
            format!("Unsupported data output format: {}", ext)
        )),
    }
}

/// Parse CSV to JSON array of objects (first row as headers).
fn csv_to_json(csv_str: &str) -> Result<serde_json::Value, ConvertError> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .from_reader(csv_str.as_bytes());

    let _headers = reader.headers()
        .map_err(|e| ConvertError::conversion_failed(format!("CSV header error: {}", e)))?
        .clone();

    let mut rows = Vec::new();
    for result in reader.deserialize::<serde_json::Value>() {
        let row = result
            .map_err(|e| ConvertError::conversion_failed(format!("CSV row parse error: {}", e)))?;
        rows.push(row);
    }

    Ok(serde_json::Value::Array(rows))
}

/// Serialize JSON array of objects to CSV.
fn json_to_csv(value: &serde_json::Value) -> Result<Vec<u8>, ConvertError> {
    let arr = value.as_array()
        .ok_or_else(|| ConvertError::conversion_failed("JSON to CSV requires a JSON array of objects"))?;

    if arr.is_empty() {
        return Ok(Vec::new());
    }

    // Collect headers from first object
    let first = arr[0].as_object()
        .ok_or_else(|| ConvertError::conversion_failed("JSON array items must be objects for CSV"))?;
    let headers: Vec<&String> = first.keys().collect();

    let mut buf = Vec::new();
    {
        let mut writer = csv::Writer::from_writer(&mut buf);
        writer.write_record(&headers)
            .map_err(|e| ConvertError::conversion_failed(format!("CSV write header error: {}", e)))?;

        for item in arr {
            let obj = item.as_object()
                .ok_or_else(|| ConvertError::conversion_failed("JSON array items must be objects for CSV"))?;
            let row: Vec<String> = headers.iter()
                .map(|h| obj.get(*h)
                    .map(|v| match v {
                        serde_json::Value::String(s) => s.clone(),
                        serde_json::Value::Null => String::new(),
                        other => other.to_string(),
                    })
                    .unwrap_or_default())
                .collect();
            writer.write_record(&row)
                .map_err(|e| ConvertError::conversion_failed(format!("CSV write row error: {}", e)))?;
        }
        writer.flush()
            .map_err(|e| ConvertError::conversion_failed(format!("CSV flush error: {}", e)))?;
    }

    Ok(buf)
}

/// Recursively convert serde_json::Value to XML string with given root tag.
fn value_to_xml(value: &serde_json::Value, tag: &str) -> String {
    match value {
        serde_json::Value::Null => format!("<{tag}/>\n"),
        serde_json::Value::Bool(b) => format!("<{tag}>{}</{tag}>\n", b),
        serde_json::Value::Number(n) => format!("<{tag}>{}</{tag}>\n", n),
        serde_json::Value::String(s) => {
            let esc = s.replace('&', "&amp;").replace('<', "&lt;")
                .replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;");
            format!("<{tag}>{}</{tag}>\n", esc)
        }
        serde_json::Value::Array(arr) => {
            let items: String = arr.iter().map(|v| value_to_xml(v, "item")).collect();
            format!("<{tag}>\n{}</{tag}>\n", items)
        }
        serde_json::Value::Object(obj) => {
            let children: String = obj.iter().map(|(k, v)| value_to_xml(v, k)).collect();
            format!("<{tag}>\n{}</{tag}>\n", children)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_json_to_csv_happy() {
        let dir = TempDir::new().unwrap();
        let input = dir.path().join("input.json");
        let _output = dir.path().join("output.csv");

        let json_content = r#"[{"name":"Alice","age":"30"},{"name":"Bob","age":"25"}]"#;
        std::fs::write(&input, json_content).unwrap();

        let value = parse_to_value("json", json_content).unwrap();
        let csv_bytes = json_to_csv(&value).unwrap();
        let csv_str = String::from_utf8(csv_bytes).unwrap();

        assert!(csv_str.contains("name"), "CSV should contain header 'name'");
        assert!(csv_str.contains("age"), "CSV should contain header 'age'");
        assert!(csv_str.contains("Alice"), "CSV should contain data 'Alice'");
        assert!(csv_str.contains("Bob"), "CSV should contain data 'Bob'");
    }

    #[test]
    fn test_csv_to_yaml_happy() {
        let csv_content = "name,age\nAlice,30\nBob,25\n";
        let value = csv_to_json(csv_content).unwrap();

        assert!(value.is_array(), "CSV should parse to JSON array");
        let arr = value.as_array().unwrap();
        assert_eq!(arr.len(), 2, "Should have 2 data rows");

        let yaml_str = serde_yaml::to_string(&value).unwrap();
        assert!(yaml_str.contains("Alice"), "YAML should contain 'Alice'");
        assert!(yaml_str.contains("Bob"), "YAML should contain 'Bob'");
    }

    #[test]
    fn test_base64_encode_decode_roundtrip() {
        let original = "Hello, FileShift Pro! 数据转换测试 🔧".as_bytes();
        let encoded = base64::engine::general_purpose::STANDARD.encode(original);
        let decoded = base64::engine::general_purpose::STANDARD.decode(&encoded).unwrap();
        assert_eq!(decoded.as_slice(), original, "Base64 roundtrip should preserve data");
    }

    #[test]
    fn test_unsupported_data_pair() {
        // CSV → PNG should be UNSUPPORTED_FORMAT
        let result = serialize_from_value("png", &serde_json::Value::Null, &ConvertOptions {
            target_format: "PNG".to_string(),
            quality: None,
            extra_params: None,
            job_id: None,
        });
        assert!(result.is_err(), "PNG output from data converter should fail");
        let err = result.unwrap_err();
        assert_eq!(err.code, "UNSUPPORTED_FORMAT", "Error code should be UNSUPPORTED_FORMAT");
    }
}
