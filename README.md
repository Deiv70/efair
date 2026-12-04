# EFAIR

Environment-First API Invoker in Rust

**Start an EFAIR. Divorce if you fall in love.**

## Visual design

The [UI concepts](ui-concepts/index.html) show two views of the selected desktop design. A narrow icon rail and collection tree sit beside request and response panels. The lower panel switches between **Console**, which shows events, and **Run**, which lays out execution steps horizontally. A dark blue workspace keeps the content readable, while violet identifies selected controls and primary actions.

The first native GPUI implementation is available with `cargo run -p efair-gui`. It includes the request tree, method colors, request and response tabs, the Console/Run switch, and HTTP status color previews. The displayed requests and response are sample data. The Send button reports that HTTP execution is not yet connected to the shared engine.

![Console view of the selected design](ui-concepts/svg/console.svg)

![Run view of the selected design](ui-concepts/svg/run.svg)

![HTTP method colors in sidebar order](ui-concepts/svg/http-method-palette.svg)

The sidebar lists methods in this order: `OPTIONS`, `HEAD`, `GET`, `POST`, `PATCH`, `PUT`, `DELETE`, `CONNECT`, `TRACE`. This places the five primary request methods together in the center. `GET` is vivid green, `POST` violet, `PATCH` yellow, `PUT` orange, and `DELETE` red. Their HSL saturation is **95%**. The surrounding methods use distinct, quieter hues at **18%** saturation. `OPTIONS` is pale brown, `HEAD` muted green, `CONNECT` blue, and `TRACE` blue-green. Hue and lightness vary so each method remains identifiable against the dark sidebar. Method colors stay separate from the violet interface accent.

Response status codes use a separate palette in the response panel and Console. **2XX** is green for success, **4XX** is amber for a request error, **5XX** is red for a server error, and **other responses** such as 1XX and 3XX are blue. The UI concepts include compact previews of all four states.

![HTTP response status previews](ui-concepts/svg/http-status-previews.svg)

## Levels

Levels are at the core of EFAIR. Other REST clients pile up scopes that overlap in different ways, and it is hard to tell where a value really comes from. In EFAIR every `{{name}}` is resolved through **one fixed list of five levels**, and the first level that defines the name wins.

| Level | Name | What it holds |
| --- | --- | --- |
| 0 | `parameter` | Values set by scripts at run time. |
| 1 | `fields` | Columns of the current CSV iteration. |
| 2 | `secrets` | Secrets of the environment, which are a special type of variable. |
| 3 | `variables` | Variables declared in the environment. |
| 4 | `placeholders` | Default values assigned in a request or a collection. |

For example, a collection can declare `page_size = 20` as a placeholder. An environment that declares `page_size = 50` replaces it, and a CSV column called `page_size` replaces both for that iteration.

- A collection never owns a value: it can only provide a placeholder, and any environment value replaces it.
- The environment's `[general]` settings, called properties, are not a level: their names are reserved, so they never compete with the others.
- A name that no level defines is an error, never an empty string.
- A value written in plain text can never silently replace a secret.

## Guidelines

- **REST client:** EFAIR is an open-source client designed to send REST API requests over HTTP and HTTPS and inspect their responses.
- **Native GUI:** EFAIR is written in Rust and uses GPUI for its graphical user interface. It ships as a separate `efair-gui` executable, launched with `efair gui` or `efair -g|--gui`.
- **CLI by default:** The `efair` executable is the command-line interface. It runs requests and collections without launching the GUI, enabling automation and CI/CD workflows.
- **Shared execution engine:** Both the GUI and CLI use the same request execution engine to ensure consistent behavior.
- **TOML configuration:** EFAIR uses TOML as a human-friendly, declarative configuration format, designed to simplify the creation, organization, and maintenance of requests, collections, and environments.
- **JSON configuration contract:** JSON is the canonical configuration format consumed by EFAIR. Users can provide a JSON configuration directly through a command-line argument. If no JSON configuration is explicitly provided, EFAIR generates it from the workspace's TOML files. Both modes use the same configuration contract and execution engine, regardless of whether EFAIR is launched in GUI or CLI mode.
- **CSV iteration datasets:** EFAIR uses CSV files to define datasets for data-driven request and collection execution. Each row represents an iteration, and its columns provide fields that can be referenced in requests. Datasets can be reused across environments and executed through both the GUI and CLI.
- **Environment-first workspaces:** A workspace is a plain directory of TOML files. Each environment is defined by an entrypoint file (`int.toml`) that can grow into a folder of sideloaded files (variables, secrets and a `.env`) when it becomes too large. Collections are directories with one file per request.
- **General settings and free variables:** An environment separates `[general]`, the closed set of settings that EFAIR knows and integrates into its behavior, from `[variables]`, names chosen freely by the user. Their names never overlap: the `[general]` names are reserved. Any value from `[general]`, `[variables]` or `[secrets]` can be referenced as `{{name}}`.
- **Variable levels:** Values are resolved through a fixed order of five levels, described in the Levels section above, instead of overlapping scopes.
- **Pre-request and post-request scripts:** Requests and collections can run JavaScript before a request is sent and after its response arrives. Scripts use plain JavaScript for their own constants and variables, and read values through `efair.parameter.get`, which resolves the levels in order, or through `efair.field`, `efair.secret`, `efair.variable` and `efair.placeholder`, which query one level only. They write values back with `efair.parameter.update`, which changes a value at the level it was found, or `efair.parameter.set`, which creates it at the `parameter` level until the end of the run; both only live in memory. `efair.parameter.change` is the exception: it modifies the real value at any level except secrets, so the change persists after the run, but it is not allowed by default and requires `efair --param-changes-allowed` (or `param_changes_allowed = true` in `efair.toml`); `efair --param-changes-not-allowed` forbids it for a run whatever the workspace says. Rewriting a secret takes its own explicit method, `efair.parameter.changeEvenIfSecret`, which needs the same flag. Without the flag, both warn and behave as `update`. Values from secrets stay masked.
- **Strict configuration:** Anything unexpected is an error rather than a silent fallback: an unresolved variable, an unknown key in `[general]` or a secret that cannot be found. Use `efair --no-error-exit` so errors do not interrupt a run, or `efair --no-errors` to turn them into warnings.
- **Secrets by reference:** Secrets are never stored in the workspace files. They are declared as references to an OS environment variable (falling back to a local `.env` file), to a key that is read only from a `.env` file, or to a prompt asked on every run. Secret values are masked in output and logs, and the canonical JSON only carries the reference.
- **Non-interactive CLI:** The CLI is designed for CI/CD and never waits for input by default. If a run needs a prompted secret, it warns and fails before sending any request. Use `efair -i` to declare the session interactive.
- **Empty and blank secrets:** A secret that is found but empty or blank produces a warning. Use `--error-on-empty` and `--error-on-blank` to turn those warnings into errors.

EFAIR is currently in development. These guidelines describe its intended capabilities.

## Build / Package

### Windows x64

Install the stable Rust toolchain for `x86_64-pc-windows-msvc` and the MSVC C++ build tools with a Windows SDK. Run the following commands in PowerShell from the repository root:

```powershell
cargo build --release --locked -p efair -p efair-gui
```

This creates `target\release\efair.exe` (CLI and GUI launcher) and `target\release\efair-gui.exe` (native GPUI app). The GUI executable uses the Windows graphical subsystem, so opening it directly does not also open a console. Keep both executables in the same directory if you want `efair gui` or `efair --gui` to work.

To create the standalone executables and ZIP in `release`, close any running `efair-gui.exe` from that directory first, then run:

```powershell
New-Item -ItemType Directory -Path release -Force | Out-Null
Copy-Item target\release\efair.exe release\efair.exe -Force
Copy-Item target\release\efair-gui.exe release\efair-gui.exe -Force
Compress-Archive -Path release\efair.exe,release\efair-gui.exe,README.md,LICENSE `
  -DestinationPath release\efair-windows-x64.zip -Force
```

The ZIP contains both executables, this README, and the license. Extract it before running `efair.exe gui`, or launch `efair-gui.exe` directly. The CLI currently has no request execution implementation; the GUI displays sample data while its HTTP engine is being built.
