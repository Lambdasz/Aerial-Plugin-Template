# Aerial Analytics Plugin Template

Starter for a new analysis plugin of the
[Aerial Analytics Platform](https://github.com/Lambdasz/Aerial-Analytics-Platform). It has the
same layout, checks and release workflow as the platform's own plugins, so a plugin made from it
installs, runs and ships the same way. Its analysis is a sample: it reads the image and its
ground footprint and reports a few metrics.

- **Plugin ID:** `template-analysis-plugin`
- **Version:** `1.3.0`
- **Runtime:** Rust binary (`bin/main`)
- Carries the `demo` tag, so the app installs it disabled.

## What is in it

| Path                         | What it does                                                                                                                           |
| ---------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `plugin.yaml`                | The plugin's whole contract: identity, runtime, parameters, inputs, outputs and an example payload.                                   |
| `src/lib.rs`                 | The analysis (`analyze`) and the health check. Replace the sample metrics here.                                                         |
| `src/main.rs`                | The command line: reads `payload.yaml`, prints `PROGRESS:` lines, writes `result.yaml`.                                                 |
| `src/contract_check.rs`      | Checks parameters against `plugin.yaml` and rejects incomplete JPEGs. Shared verbatim with the other RGB plugins; do not edit it here. |
| `testdata/`                  | JPEG fixtures for `contract_check.rs`'s tests.                                                                                         |
| `Cargo.toml`                 | Depends on `aap-geo`, the platform's shared geometry, pinned to a commit of the main repository.                                      |
| `.github/workflows/build.yml` | Tests and Clippy on every push, plugin zips for Linux, macOS and Windows, and a GitHub release for a `v*` tag.                        |

## Start a plugin

1. Click **Use this template** on GitHub (or fork the repository), and name the new repository
   `Aerial-Plugin-<Name>`.
2. In `plugin.yaml`, set `metadata.id`, `name`, `version`, `description`, `category` and `tags`.
   The id must be unique; it names the plugin's folder in the app and its stored results.
   Remove `demo` from `tags` when the plugin should start enabled.
3. In `Cargo.toml`, set `name`, `version` (the same as `plugin.yaml`) and `description`, and the
   library `name`. Rename `template_plugin` in `src/main.rs` to match.
4. Add the plugin's settings under `parameters` and its results under `outputs`. The app checks
   requests against them before the plugin starts, and `contract_check.rs` checks them again.
5. Replace `sample_metrics` in `src/lib.rs` with the analysis. Keep the image check and use
   `aap_geo` for anything spatial (`resolve_photo_bounds`, `aoi_polygons`,
   `polygons_pixel_mask`, pixel ↔ lon/lat) instead of writing your own.
6. If the shipped build needs Cargo features, list them under
   `[package.metadata.aap] release-features` in `Cargo.toml`. The workflow builds with them.
7. Model weights are never put in the zip. List them under `assets:` in `plugin.yaml` (an `https`
   URL, `sha256` and `size_bytes`); the app downloads them after the user agrees and passes their
   folder in `AAP_PLUGIN_ASSETS_DIR`. Report `unhealthy` from the health check while they are
   missing.

To follow a newer `aap-geo`, change its `rev` in `Cargo.toml` to a later commit of the main
repository and run `cargo update -p aap-geo`.

## The command-line contract

```text
main --healthcheck
main --input <payload.yaml> --output <result.yaml>
```

`--healthcheck` prints one JSON object with `status` (`healthy` or `unhealthy`), `plugin_id`,
`version` and `runtime`. A run reads the execution payload, may print
`PROGRESS: {"job_id": "...", "percent": 40, "stage": "..."}` lines, and writes a result with
`execution_id`, `status`, `execution_time_ms`, `metrics`, `artifacts` and `error`. Artifacts go
in the payload's `output_dir`. The schemas are in the main repository's
[`schemas/`](https://github.com/Lambdasz/Aerial-Analytics-Platform/tree/main/schemas) folder.

The app sends image bounds as an unrotated north-up box; pick them with
`aap_geo::resolve_photo_bounds`, which applies the order every plugin uses: the `image_bounds`
parameter, the AOI, `target.metadata.bounds`, then GPS and GSD.

## Build and test

Install Rust with [rustup](https://rustup.rs/), then:

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release --bin main
mkdir -p bin && cp target/release/main bin/main
./bin/main --healthcheck
```

On Windows the binary is `target/release/main.exe`, copied to `bin/main.exe`.

To try a run, save the `examples.payload` block of `plugin.yaml` as `payload.yaml`, point
`target.image_path` at a photo, and run `./bin/main --input payload.yaml --output result.yaml`.

## Release

Set the same version in `plugin.yaml` and `Cargo.toml`, merge, then push a matching tag:

```bash
git tag v1.3.0
git push origin v1.3.0
```

The **Build** workflow refuses a tag that does not match `plugin.yaml`, builds the plugin on
Linux, macOS and Windows, and attaches one zip per platform to the GitHub release, named
`<id>-<version>-<os>-<arch>.zip`. Users install a zip from **Plugin Manager → Install plugin**.

## License

GNU General Public License v3.0 or later. See [LICENSE.md](LICENSE.md).
