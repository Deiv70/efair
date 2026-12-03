# EFAIR glossary (DRAFT)

> Working vocabulary, collected as the design settles. Detailed rules live in [workspace-draft.md](workspace-draft.md).

## Workspace

| Term | Meaning |
|---|---|
| **Workspace** | A plain directory of TOML, CSV and `.env` files that EFAIR reads. |
| **Environment** | A named set of settings, variables and secrets (`int`, `pre`, `pro`...). The environment is what the whole tool is organised around ("environment-first"). |
| **Entrypoint** | The file `X.toml` that defines environment `X`. Always required. |
| **Sideload** | Extra files an environment loads next to its entrypoint, listed in `X/env.toml` under `[sideload]`: variable files, secret files and a `.env`. |
| **`include`** | Root key of an entrypoint that links to an explicit `env.toml`, to reuse another environment's sideload folder. |
| **Collection** | A directory of requests that can be run together, with an optional order. |
| **Request** | One HTTP call, defined in its own file. |
| **Dataset** | A CSV file; each row is one iteration of a request or collection. |
| **Run** | One execution of requests or collections, made of one or more iterations. |
| **Iteration** | One pass over a request or collection, driven by one CSV row. |
| **Canonical JSON** | The single configuration document the engine consumes. EFAIR generates it from the TOML files, or the user provides it directly. |

## Values and levels

A `{{name}}` is resolved through the **levels**, from most to least preferred:

| Level | Term | Where it comes from |
|---|---|---|
| 0 | **parameter** | Values created at run time by scripts (`efair.parameter.set`). |
| 1 | **fields** | Columns of the current CSV iteration. |
| 2 | **secrets** | Environment `[secrets]`. A secret is a special type of variable. |
| 3 | **variables** | Environment `[variables]`: names chosen freely by the user. |
| 4 | **placeholders** | Default values assigned in a request or a collection. |

| Term | Meaning |
|---|---|
| **Properties** | The settings EFAIR knows and integrates into its behaviour (`base_url`, `timeout_ms`...), held in the environment `[general]` section. They are not a level: their names are **reserved**, so nothing else can declare them and there is nothing to prioritise. They are still referenceable as `{{name}}`. |
| **`[general]`** | The section that holds the properties. A closed set: any key that is not a property is an error. |
| **Reference** | How a secret is declared: where its value comes from (`env`, `file_key` or `prompt`), never the value itself. |
| **Masked** | A secret value shown as `****` in output, logs and the GUI. A value derived from a secret stays masked. |
| **Unresolved** | A name that no level defines. Always an error, never an empty string. |
| **Empty / blank** | A secret that is found but is `""` (empty) or only whitespace (blank). A warning; `--error-on-empty` and `--error-on-blank` make them errors. |

## Runs

| Term | Meaning |
| --- | --- |
| **Run file** | `X.run.toml`: names the environment and collection to run, its scripts and its success criteria. |
| **Failure** | An unmet expectation, such as a request `[[assert]]` that does not hold. Counted per request and per iteration. |
| **Error** | A problem with the configuration or the engine (unresolved variable, missing secret). It interrupts the run unless `--no-error-exit` or `--no-errors` is used. |
| **Warning** | Reported, and never changes the result. |
| **`[success]`** | When the run as a whole is successful: `max_failures` and `ignore`. It cannot make an error successful. |

## Scripts

| Term | Meaning |
|---|---|
| **Pre-request script** | JavaScript run before a request is sent. |
| **Post-request script** | JavaScript run after the response arrives. |
| **`efair.parameter.get`** | Reads a name, resolving the levels in order. |
| **`efair.field` / `.secret` / `.variable` / `.placeholder`** | Read from one level only. |
| **`update`** | Changes a value at the level where it was found, in memory. |
| **`set`** | Creates a value at level 0 (`parameter`) until the end of the run. |
| **`change`** | Modifies the real, stored value at any level except secrets, writing a changed copy of the CSV for `fields` (the original is kept as `.bak`, and an older `.bak` is renamed with a timestamp) and the last loaded file for `variables`. A name that existed only at level 0 is appended to the entrypoint's `[variables]`, with a warning. Needs `--param-changes-allowed`; without it, warns and behaves as `update`. |
| **`changeEvenIfSecret`** | Like `change`, but also allowed to modify a secret. Needs `--param-changes-allowed` too. If the secret cannot be stored (OS variable, `prompt`), it warns and carries on in memory. |
| **`isSetOnRuntime`** | Tells whether a name was created by a script (`efair.parameter.isSetOnRuntime("key")`). |

## Command line

| Term | Meaning |
|---|---|
| **`efair`** | The CLI, and the entry point for everything else. |
| **`efair gui`, `efair -g\|--gui`** | Launches the separate `efair-gui` executable. |
| **`-i`, `--interactive`** | Declares the session interactive, so `prompt` secrets can be asked. The CLI is non-interactive by default. |
| **`--no-error-exit`** | An error does not interrupt the run: it is reported and the run goes on. |
| **`--no-errors`** | Converts errors into warnings. |
| **`--error-on-empty`, `--error-on-blank`** | Turn empty / blank secret warnings into errors. Same as `error_on_empty` / `error_on_blank = true` in `efair.toml`. |
| **`--param-changes-allowed`** | Allows scripts to persist changes with `change`. Same as `param_changes_allowed = true` in `efair.toml`, which is `false` by default. |
| **`--param-changes-not-allowed`** | Forbids persistent changes for that run, even if `efair.toml` allows them. |

## Crates

| Crate | Role |
|---|---|
| `efair-core` | Shared model and execution engine. |
| `efair` | The CLI binary. |
| `efair-gui` | The GPUI graphical interface. |
