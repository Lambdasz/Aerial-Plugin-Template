# Plugin Template

The canonical starter template for an Aerial Analytics Platform plugin. It runs as a Python script,
returns sample metrics, and carries the `demo` tag, so the app discovers it **disabled**.

- **Plugin ID:** `template-analysis-plugin`
- **Version:** 1.1.0
- **Runtime:** Python (`main.py`)

## Install

1. Download `template-analysis-plugin-1.1.0-<os>-<arch>.zip` from the
   [release page](https://github.com/Lambdasz/Aerial-Plugin-Template/releases/tag/v1.1.0).
2. In the app, open **Plugin Manager**, choose **Install plugin**, and pick the ZIP.
3. Enable the plugin and run its health check.

## Start a new plugin

Copy this repository, then:

1. Change `metadata` in `plugin.yaml`: `id` (lowercase letters, digits, `-` and `_`), `name`,
   `version` and `description`.
2. Remove `demo` from `metadata.tags`; otherwise your plugin starts disabled too.
3. Replace the sample calculation in `main.py` and keep the CLI contract:
   `--healthcheck`, and `--input <payload.yaml> --output <result.yaml>`.
4. List Python packages in `requirements.txt`; the app installs them for `python` plugins.
5. Declare every parameter under `parameters`; the Plugin Manager builds its form from that list.

Layout:

```text
plugin.yaml         # identity, runtime, parameters, inputs, outputs, examples
main.py             # entry point (--healthcheck | --input | --output)
requirements.txt    # Python dependencies, including pyyaml
```

The manifest and the execution payload/result must match the platform schemas
`schemas/plugin.schema.yaml`, `schemas/execution_payload.schema.yaml` and
`schemas/execution_result.schema.yaml` in the
[platform repository](https://github.com/Lambdasz/Aerial-Analytics-Platform/tree/main/schemas).

## Command line

```bash
python main.py --healthcheck
python main.py --input payload.yaml --output result.yaml
```

## Package a release

`npm run plugins:pack` in the platform repository builds one installable ZIP per plugin under
`plugins/dist/`. A plugin ships without model weights; list any large asset under `assets:` in
`plugin.yaml` so the app asks the user before downloading it.

## License

GNU General Public License v3.0 or later. See [LICENSE.md](LICENSE.md).
