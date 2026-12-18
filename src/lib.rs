//! Starter plugin for the Aerial Analytics Platform.
//!
//! It implements the whole plugin contract with a sample analysis, so a new
//! plugin starts from something that already installs, runs and reports:
//!
//! - [`healthcheck_info`] answers `--healthcheck`.
//! - [`analyze`] turns an execution payload into an execution result. It
//!   checks the request against `plugin.yaml` ([`contract_check`]), rejects
//!   incomplete JPEGs, reads the image size, and finds the image's ground
//!   footprint through `aap-geo` in the order every plugin uses.
//! - `main.rs` is the thin command-line shell: it reads `payload.yaml`, prints
//!   `PROGRESS:` lines and writes `result.yaml`.
//!
//! Replace the sample metrics in [`analyze`] with the plugin's own analysis.

#![warn(missing_docs)]

pub mod contract_check;

use aap_geo::{ground_size_m, resolve_photo_bounds, BoundsSources};
use serde_json::{json, Map, Value};

/// The `metadata` block of `plugin.yaml`, read from the embedded manifest.
fn manifest_metadata() -> Value {
    serde_yaml::from_str::<Value>(contract_check::MANIFEST_YAML)
        .ok()
        .and_then(|manifest| manifest.get("metadata").cloned())
        .unwrap_or(Value::Null)
}

/// The JSON line printed for `--healthcheck`. A real plugin reports
/// `unhealthy` when its default configuration cannot run (for example
/// missing model weights).
pub fn healthcheck_info() -> Value {
    let metadata = manifest_metadata();
    json!({
        "status": "healthy",
        "plugin_id": metadata["id"],
        "version": metadata["version"],
        "runtime": "binary",
    })
}

/// A finished result with `status: success`.
fn success(execution_id: &str, elapsed_ms: u64, metrics: Map<String, Value>) -> Value {
    json!({
        "execution_id": execution_id,
        "status": "success",
        "execution_time_ms": elapsed_ms,
        "metrics": metrics,
        "artifacts": {},
        "error": null,
    })
}

/// A result with `status: failure` and the reason in `error`.
pub fn failure(execution_id: &str, elapsed_ms: u64, error: &str) -> Value {
    json!({
        "execution_id": execution_id,
        "status": "failure",
        "execution_time_ms": elapsed_ms,
        "metrics": {},
        "artifacts": {},
        "error": error,
    })
}

/// The payload's `execution_id`, or `exec_unknown`.
pub fn execution_id(payload: &Value) -> &str {
    payload["execution_id"].as_str().unwrap_or("exec_unknown")
}

/// Runs the sample analysis on one image. `elapsed_ms` reports how long the
/// caller has been running, so the result can carry it.
///
/// Metrics: `primary_metric` (`example_number` × 100), `count_metric` (128
/// when `example_boolean` is on), the image size, and `ground_area_m2` when
/// the image's bounds are known.
pub fn analyze(payload: &Value, elapsed_ms: impl Fn() -> u64) -> Value {
    let id = execution_id(payload);
    match sample_metrics(payload) {
        Ok(metrics) => success(id, elapsed_ms(), metrics),
        Err(error) => failure(id, elapsed_ms(), &error),
    }
}

/// The analysis itself. Replace this with the plugin's own work.
fn sample_metrics(payload: &Value) -> Result<Map<String, Value>, String> {
    let empty = Value::Object(Map::new());
    let parameters = payload.get("parameters").unwrap_or(&empty);
    let metadata = &payload["target"]["metadata"];

    // 1. The request must match this plugin's own contract.
    contract_check::validate_parameters(contract_check::MANIFEST_YAML, parameters)?;

    // 2. Read the image, refusing a JPEG whose picture is incomplete.
    let image_path = payload["target"]["image_path"]
        .as_str()
        .filter(|path| !path.is_empty())
        .ok_or("target.image_path is missing")?;
    let bytes = std::fs::read(image_path)
        .map_err(|error| format!("could not read {image_path}: {error}"))?;
    contract_check::check_image_integrity(&bytes)?;
    let image = image::load_from_memory(&bytes)
        .map_err(|error| format!("could not decode {image_path}: {error}"))?;
    let (width, height) = (image.width() as usize, image.height() as usize);

    // 3. Where the image lies on the ground, in the order every plugin uses:
    //    image_bounds parameter, AOI, metadata.bounds, then GPS + GSD.
    let bounds = resolve_photo_bounds(&BoundsSources {
        payload,
        parameters,
        metadata,
        gsd_m: metadata["gsd_m"].as_f64(),
        gsd_overridden: false,
        width_px: width,
        height_px: height,
    });

    // 4. Sample metrics from the parameters.
    let number = parameters["example_number"].as_f64().unwrap_or(0.5);
    let counted = parameters["example_boolean"].as_bool().unwrap_or(true);

    let mut metrics = Map::new();
    metrics.insert("primary_metric".into(), json!(number * 100.0));
    metrics.insert("count_metric".into(), json!(if counted { 128 } else { 0 }));
    metrics.insert("image_width_px".into(), json!(width));
    metrics.insert("image_height_px".into(), json!(height));
    if let Some(bounds) = bounds {
        let (width_m, height_m) = ground_size_m(bounds);
        metrics.insert("ground_area_m2".into(), json!(width_m * height_m));
    }
    Ok(metrics)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(path: &std::path::Path) {
        image::RgbImage::from_pixel(4, 3, image::Rgb([40, 160, 60]))
            .save(path)
            .unwrap();
    }

    #[test]
    fn healthcheck_reports_the_manifest_identity() {
        let info = healthcheck_info();
        assert_eq!(info["status"], "healthy");
        assert_eq!(info["plugin_id"], "template-analysis-plugin");
        assert_eq!(info["runtime"], "binary");
    }

    #[test]
    fn sample_run_reports_size_and_ground_area() {
        let dir = std::env::temp_dir().join(format!("template-plugin-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let image = dir.join("photo.png");
        png(&image);
        let payload = json!({
            "execution_id": "exec_test",
            "target": {
                "image_path": image.to_str().unwrap(),
                "metadata": { "bounds": [110.0, -7.0, 110.001, -6.999] },
            },
            "parameters": { "example_number": 0.25, "example_boolean": false },
        });
        let result = analyze(&payload, || 3);
        std::fs::remove_dir_all(&dir).ok();

        assert_eq!(result["status"], "success", "{result}");
        assert_eq!(result["execution_time_ms"], 3);
        let metrics = &result["metrics"];
        assert_eq!(metrics["primary_metric"], 25.0);
        assert_eq!(metrics["count_metric"], 0);
        assert_eq!(metrics["image_width_px"], 4);
        let area = metrics["ground_area_m2"].as_f64().unwrap();
        assert!((12_000.0..12_500.0).contains(&area), "{area}");
    }

    #[test]
    fn out_of_range_parameter_fails_before_reading_the_image() {
        let payload = json!({
            "execution_id": "exec_bad",
            "target": { "image_path": "/does/not/exist.png" },
            "parameters": { "example_number": 5.0 },
        });
        let result = analyze(&payload, || 0);
        assert_eq!(result["status"], "failure");
        assert!(result["error"].as_str().unwrap().contains("example_number"));
    }
}
