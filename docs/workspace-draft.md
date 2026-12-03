# Workspace layout (DRAFT)

> Draft for review. Nothing here is implemented; every name and key is open to change.

## Directory layout

```
my-workspace/
├── efair.toml                  # workspace settings (default environment, etc.)
├── environments/
│   ├── int.toml
│   ├── pre.toml
│   ├── pro.toml
│   ├── local-int.toml          # entrypoint, always required
│   ├── local-int-tmp.toml      # another entrypoint reusing local-int/ through `include`
│   └── local-int/              # optional, only when the entrypoint grows too large
│       ├── env.toml            # sideload index: which files to load
│       ├── variables.toml
│       ├── variables-override.toml
│       ├── secrets.toml        # references only, safe to commit
│       └── .env                # local secret values, git-ignored
├── collections/
│   └── users/
│       ├── collection.api.toml         # collection metadata, shared settings, order
│       ├── list-users.req.toml         # one request per file
│       ├── create-user.req.toml
│       ├── datasets/
│       │   └── example.csv             # collection-level datasets
│       └── runs/
│           ├── example-test.run.toml   # collection-level run
│           └── example-test/           # its scripts, by convention
│               ├── create-user.prereq.js
│               └── create-user.posreq.js
├── datasets/
│   └── multicollection-example.csv     # workspace-level datasets
└── runs/
    ├── multicollection-test.run.toml   # workspace-level run
    └── multicollection-test/
        ├── prereq.js
        └── posreq.js
```

Datasets and runs both come in **two kinds**, with the same shape: one inside a collection (`collections/<name>/datasets/`, `collections/<name>/runs/`) and one at the workspace level (`datasets/`, `runs/`).

Rules of thumb:

- An environment is defined by its **entrypoint** `X.toml`, which is always required. It can optionally be linked to an `env.toml` (by default `X/env.toml`) that sideloads more files, see *Sideloading*.
- A folder `X/` is never an environment by itself. If no entrypoint links to it, it is ignored (and reported as a warning).
- One directory per collection, one file per request.
- Names come from the entrypoint file name (`int.toml` -> environment `int`).

## `efair.toml`

```toml
version = 1
default_environment = "int"

## By Default:
#bak_csv = true      # keep a .bak of a CSV rewritten by `change`
#bak_env = false     # keep a .bak of a .env rewritten by `change`
#param_changes_allowed = false   # same as running with `--param-changes-allowed`
#error_on_empty = false          # same as running with `--error-on-empty`
#error_on_blank = false          # same as running with `--error-on-blank`
```

These settings are written commented out above because they show the defaults.

- The two `bak_*` settings control the backups made when `efair.parameter.change` rewrites a file (see *Scripts*): a CSV is backed up, a `.env` is not.
- `param_changes_allowed` is the workspace-level switch for persistent changes. It is `false` by default, the same as not passing `--param-changes-allowed`. Setting it to `true` lets scripts persist changes in every run of this workspace, without the flag.
- `error_on_empty` and `error_on_blank` are the workspace-level versions of `--error-on-empty` and `--error-on-blank` (see *Secrets*). With `true`, an empty or blank secret is an error in every run of this workspace, instead of a warning.

## Environment: `environments/int.toml`

```toml
version = 1

[general]
timeout_ms = 5000
base_url = "https://api-int.example.com"
api_version = "v2"

[variables]
timestampFormat = "YYYY-MM-DD"

# Secrets are never stored in the file, only references to where they come from.
[secrets]
jwt = { env = "JWT" }
```

An environment has three sections:

- **`[general]`**: settings the app knows about. EFAIR suggests these keys and integrates them into its behaviour in some way (for example `timeout_ms`, `base_url`, `api_version`). Like any other key, they can be referenced as `{{name}}`. The exact names of the `[general]` keys are **reserved**: declaring one of them in `[variables]` or `[secrets]` is an error, so a name never means two things. Conversely, `[general]` accepts **only** the keys defined by the app: any other key is an error (this also catches typos such as `timeout_msec`). Free names belong in `[variables]`.
- **`[variables]`**: names chosen freely by the user, to be referenced from requests and collections as `{{name}}`. EFAIR gives them no meaning of its own.
- **`[secrets]`**: references to where a secret comes from, see *Secrets*.

## Sideloading

An environment `X` grows in two steps, so small setups stay small:

1. **Small:** everything lives in the entrypoint `X.toml`.
2. **Large:** the entrypoint links to an `env.toml` that lists the extra files to load. Those files are applied after the entrypoint, so they win on conflicts.

**The link, from the entrypoint to `env.toml`**

- **By convention** (nothing to write): `X.toml` links to `X/env.toml`, if it exists.
- **Explicitly**, with the root key `include`, a single path relative to the entrypoint. It replaces the convention and lets several entrypoints share the same folder:

```toml
# environments/local-int-tmp.toml
version = 1
include = "local-int/env.toml"      # reuse the sideload of another environment

[general]
base_url = "https://api-int.example.com"
```

`include` is a root key, so it must be written before the first `[table]`: after a table header, TOML would read it as part of that table.

**The index, `env.toml`**

`[sideload]` says which files to load. Every path is relative to the directory of the `env.toml`, so a shared folder works for every entrypoint that links to it.

```toml
# environments/local-int/env.toml
[sideload]
env_file = ".env"                                              # default, shown for clarity
variables = ["variables.toml", "variables-override.toml"]      # one path or a list; later wins
secrets = "secrets.toml"                                       # one path or a list; later wins
```

```toml
# environments/local-int/variables-override.toml
[variables]
timestampFormat = "YYYY-MM-DDTHH:mm:ssZ"
idCrm = 4101010
```

```toml
# environments/local-int/secrets.toml (references only, never values)
[secrets]
jwt = { file_key = "JWT" }
otp = { prompt = "OTP code" }
```

Rules:

- Load order: the entrypoint, then the `variables` files in order, then the `secrets` files in order. Later wins on conflicts.
- Sideloaded variables are merged key by key into `[variables]`. A secret is replaced as a whole, so sources are never mixed.
- `env.toml` cannot link to other `env.toml` files, so there are no include cycles.
- An implicit (by-convention) file that does not exist is silently ignored. An explicit `include`, or a path listed in `[sideload]`, that does not exist is an error.
- `secrets` files hold references only and are safe to commit. The `.env` file holds secret values and must stay out of git.

## Secrets

A secret is declared in `[secrets]` as a **reference**; its value is never written in the workspace files.
Three sources are supported:

```toml
[secrets]
# 1. The base case, and the one to use in CI/CD.
#    Looks in the OS environment first, then in the sideloaded .env file.
api_token = { env = "EFAIR_INT_API_TOKEN" }

# 2. Only from a .env file, never from the OS environment. Pick one of the two forms:
db_password = { file_key = "DB_PASSWORD" }                                  # file declared by [sideload] env_file
# db_password = { file = ".secrets/int.env", file_key = "DB_PASSWORD" }     # explicit file

# 3. Asked on every run, never stored
otp = { prompt = "OTP code" }
```

- Exactly one source per secret; combining `env`, `file_key` and `prompt` is an error.
- For `env`, the OS environment wins over the `.env` file, so a secret injected by CI is never overridden by a local file.
- A secret that cannot be found is an **error**, like any other unresolved variable. This includes a missing key and a commented-out line (`# JWT=abc`) in a `.env` file, an unset `env` variable, and a `file_key` with no `.env` file to read from.
- A secret that is found but **empty or blank** (`JWT=`, `JWT=""`, or only whitespace) is a **warning**: it resolves to its literal value and the run continues. The warning names the secret and its source, never the value.
- CLI flags promote those warnings to errors:
  - `--error-on-empty`: a zero-length secret (`JWT=`, `JWT=""`) is an error.
  - `--error-on-blank`: a whitespace-only secret is an error too, and also implies `--error-on-empty`, since an empty value is blank.
- Values are masked (`****`) in CLI output, logs and the GUI.
- The canonical JSON only carries the reference (`{ "env": "..." }`), never the value.
- The CLI is **non-interactive by default**, since it is designed to run in CI/CD. If a run needs a `prompt` secret, `efair` prints a warning naming the secret and **fails** (non-zero exit code) before sending any request, instead of waiting for input.
- `efair -i` (`--interactive`) declares the session interactive, so `prompt` secrets are asked on the terminal. The GUI is always interactive.
- Prompted values are read without echo and are never written to disk, logs or the canonical JSON.
- OS credential store support (Windows Credential Manager, Keychain, libsecret) is out of scope until late in the project.

## Runs

A run file describes one way of executing requests: in which environment, with which scripts and when it counts as successful. Runs come in **two kinds**.

**A collection-level run**, in `collections/users/runs/example-test.run.toml`. The collection is implicit, because of where the file is:

```toml
[defaults]
env = "int"                 # environment to use

[success]
## By Default:
#max_failures = 0           # failures tolerated in total (0 = none)
ignore = ["list-users"]     # requests whose failures do not count
```

Its scripts need no section: by convention they are the files `example-test/<request>.prereq.js` and `example-test/<request>.posreq.js`, next to the run file (`example-test/create-user.prereq.js` runs around the request `create-user`).

**A workspace-level run**, in `runs/multicollection-test.run.toml`, which can span several collections and lists its scripts explicitly, one entry per request:

```toml
[defaults]
env = "int"
collections = [ "users" ]

[scripts]
test1 = { req = "users/create-user", prereq = "prereq.js", posreq = "posreq.js" }
test2 = { req = "users/list-users", prereq = "prereq.js", posreq = "posreq.js" }

[success]
max_failures = 100
```

- **`[defaults]`** names the environment (and, at workspace level, the collections). They are defaults: the command line can replace them.
- **`[scripts]`** links a request, identified as `<collection>/<request file name without .req.toml>`, to its pre-request and post-request scripts. The keys (`test1`, `test2`) are just labels. The script paths are relative to the folder named like the run (`runs/multicollection-test/`).
- **`[success]`** says when the run as a whole is successful.

**Error, failure and warning** are three different things:

- A **failure** is an unmet expectation: an `[[assert]]` of a request that does not hold. It is counted per request and per iteration.
- An **error** is a problem with the configuration or the engine (an unresolved variable, a missing secret). It is not counted: it interrupts the run, unless `--no-error-exit` or `--no-errors` is used.
- A **warning** is reported and never changes the result.

**Exit status of a run.** It is successful when **no error** has appeared **and** `[success]` is met. With an empty `[success]`, the default is that no assertion fails. `[success]` cannot make an error successful.

## Errors and warnings

EFAIR is strict by default: anything unexpected is an error that interrupts the run (an unresolved variable, an unknown key in `[general]`, a secret that cannot be found...). Two flags relax that for a single run, and they are the counterpart of the strictness settings (`error_on_empty`, `error_on_blank`):

| Flag | Effect |
| --- | --- |
| `efair --no-error-exit` | An error does not interrupt the run: it is reported, and the run goes on. |
| `efair --no-errors` | Errors are converted into warnings. |

Their difference: with `--no-error-exit` the error is still an error, it just no longer stops the run; with `--no-errors` it is no longer an error at all.

**Exit status.** If an error has appeared during the run, the exit status is **not successful** (non-zero), also with `--no-error-exit`. EFAIR has no flag to hide that: a pipeline that needs a successful status whatever happens does it in the shell, for example `efair ... || true`. A warning never changes the exit status.

## Collection: `collections/users/collection.api.toml`

```toml
version = 1
name = "Users"

# Execution order for `efair run users`. Omitted requests run alphabetically.
# (A root key: it must come before the first [table].)
order = ["list-users", "create-user"]

# Applied to every request in the collection.
[defaults]
base_url = "{{base_url}}/{{api_version}}"
headers = { Authorization = "Bearer {{api_token}}", Accept = "application/json" }

# Placeholders: default values, used only when the name is not defined by a CSV field,
# a secret or an environment variable.
[placeholders]
page_size = 20
```

## Request: `collections/users/create-user.req.toml`

```toml
version = 1
name = "Create user"
method = "POST"
url = "{{base_url}}/users"

[headers]
Content-Type = "application/json"

[query]
notify = "true"

[body]
type = "json"
content = '''
{ "name": "{{name}}", "email": "{{email}}" }
'''

# Optional dataset: one iteration per CSV row, columns become fields.
[iterate]
dataset = "example.csv"

[[assert]]
status = 201
```

## Scripts: pre-request and post-request

A request (and a collection, for all its requests) can run a JavaScript script before the request is sent and another after the response arrives. Declaration (proposed):

```toml
[scripts]
pre  = "scripts/sign.js"        # a path, or inline code with '''...'''
post = "scripts/extract-id.js"
```

Inside a script:

- Constants and variables are plain JavaScript (`const`, `let`) and live only in that script run.
- `efair.parameter.get("name")` resolves a name through the usual priority: fields, secrets, variables and placeholders (and the reserved `[general]` names). An unresolved name throws an error, like an unresolved `{{name}}` does.
- A value obtained from a secret stays masked in output and logs, even when the script copies it into another variable or header.

```js
// pre-request
const token = efair.parameter.get("jwt");           // a secret, masked in logs
const page  = efair.parameter.get("page_size");     // placeholder or whatever overrides it
```

To read from **one specific level only**, each level has its own accessor. It looks at that level and nowhere else, so a name defined only in another level is not found there:

```js
efair.field.get("email");              // only the CSV iteration
efair.secret.get("jwt");               // only [secrets] (the value stays masked)
efair.variable.get("timestampFormat"); // only the environment [variables]
efair.placeholder.get("page_size");    // only the request / collection placeholders
```

`efair.parameter.get("name")`, on the other hand, goes through all the levels in order.

Level 0 cannot be read on its own with `get`. To know whether a name was created by a script, there is a dedicated method, `efair.parameter.isSetOnRuntime("parameterKey")`:

```js
if (!efair.parameter.isSetOnRuntime("userId")) {   // true only if a script did `set("userId", ...)`
  efair.parameter.set("userId", body.id);
}
```

It returns a boolean and never the value: the value is read with `efair.parameter.get`, which finds it at level 0 first.

A script can also write values back, in three different ways:

```js
// post-request
efair.parameter.update("page_size", 50);   // changes the value where it was found, in memory
efair.parameter.set("userId", body.id);    // creates a value at level 0, above everything, in memory
efair.parameter.change("page_size", 50);   // changes the real value, where it is stored
```

- **`update(key, value)`** changes the value **at the exact level where it is resolved from** (a field, a secret, a variable or a placeholder). The name keeps its place in the priority order, with the new value, for as long as that level lives. So it is an error if the name does not resolve anywhere.
- **`set(key, value)`** creates the value at **level 0 (`parameter`)**, the most preferred one, which sits above `fields`. It stays there until the end of the run, so it overrides whatever the lower levels say for that name, and it can create names that did not exist.

- **`change(key, value)`** modifies the **real value**, not only the run-time one: the value is changed where it is stored, so it is still there after the run ends. It works on **any level except secrets**, and it is **not allowed by default**: it only works when the run was started with `efair --param-changes-allowed`.
- **`changeEvenIfSecret(key, value)`** is the same as `change`, but it is also allowed to modify a **secret**. It exists to make that case explicit: a script has to say, by name, that it means to rewrite a secret. It needs `--param-changes-allowed` too.

`update` and `set` never write to a file: their changes live in memory for the run. `change` is the only one that persists. Where exactly the new value is written for each level is still open (see the open questions).

`efair --param-changes-allowed` explicitly lets scripts persist changes in that run. Without it, no run can rewrite the workspace, which is the safe default for CI/CD.

Its counterpart, `efair --param-changes-not-allowed`, forbids persistent changes for that run even when `param_changes_allowed = true` is set in `efair.toml`. A pipeline can therefore always guarantee a read-only run, whatever the workspace says.

Without the flag, a `change` or `changeEvenIfSecret` call does not fail: EFAIR prints a **warning** and runs it as an `update` instead. The value changes in memory for the run, exactly like `update`, and nothing is written to disk, so the script keeps working.

**Where a change is written**, level by level (with `--param-changes-allowed`):

- **`fields`:** the cell of the current iteration is changed in the CSV file. The original is never edited in place: EFAIR writes a **copy** with the changes applied as the run goes on, and at the end it renames the copy to replace the original, leaving the original as `users.csv.bak` (this backup is on by default and can be turned off with `bak_csv = false` in `efair.toml`). If a `users.csv.bak` already exists from a previous run, it is first renamed to `users.csv.YYYY_MM_DD-HH_mm_ss.bak` (for example `users.csv.2026_12_01-10_30_00.bak`), so no backup is ever overwritten. If the run is interrupted, the original is still intact.
- **`variables`:** the value is rewritten in the file it ends up being loaded from. With sideloaded overrides, that is the file loaded **last**, the one whose value was winning.
- **`placeholders`:** the request or collection file where the placeholder is defined.
- **`secrets`:** only with `changeEvenIfSecret`, and in the `.env` file when the secret is read from one. No backup of the `.env` is made by default; `bak_env = true` in `efair.toml` turns it on.
- **A name that exists in no level below 0** (it was only created by `set`): `change` saves it as a **new variable of the environment** and prints a warning, because that name did not exist anywhere before. It is written at the **end of the `[variables]` of the entrypoint** (the section is created if it does not exist yet, and the entry is added if it was not there).

Even with the flag, a change is persisted **whenever it can be**. When it cannot (for example a secret that comes from an OS environment variable, which a program cannot rewrite, or from a `prompt`, which is not stored anywhere), EFAIR prints a **warning** and **carries on**: the value still changes in memory for the run, as with `update`.

Lifetimes follow from the level: a `fields` value updated in one iteration is gone with that iteration, while a `variables` value updated in one iteration is still updated in the next ones. A value kept at level 0 lives for the whole run, across all iterations.

## Dataset: `collections/users/datasets/example.csv`

```csv
name,email
Ada,ada@example.com
Linus,linus@example.com
```

A request names its dataset by file name (`dataset = "example.csv"`). The name is looked up **first in the collection's `datasets/`, then in the workspace `datasets/`**, so a collection-level dataset hides a workspace-level one with the same name. (Proposed rule, see the open questions.)

## Variable resolution

Syntax: `{{name}}`. Lookup order, highest priority first:

There are five levels (0 to 4), level 0 being a run-time level that only scripts can write to:

0. **parameter** (at run time): values created by `efair.parameter.set` in a script. The most preferred level, it lasts until the end of the run.
1. **fields**: the columns of the current CSV iteration. The most preferred level, filled at run time.
2. **secrets**: environment `[secrets]`. A secret is a special type of variable.
3. **variables**: environment `[variables]`, the variables declared by the user in the environment.
4. **placeholders**: default values assigned in the request or in the collection (`[placeholders]`). Used only when the name is not defined in any level above.
Collections and requests reference variables; they do not own them. All they can define is a placeholder, so an environment value always replaces it, never the other way round. There is no workspace-level value.

**Properties**, the environment `[general]` settings (`base_url`, `timeout_ms`...), are not a level. They are referenceable like any other value (`{{base_url}}`, `{{timeout_ms}}`), but their names are reserved: no level can declare the same name, so there is nothing to prioritise.

Every key of `[general]`, `[variables]` and `[secrets]` can be referenced as `{{name}}` (e.g. `{{timestampFormat}}`, `{{jwt}}`).

Why secrets sit right below `fields`: a plain value written in a request, a collection or a `[variables]` section can never silently replace a secret. When the same name is in `[variables]` and `[secrets]`, **the secret wins** and no error is raised.

An unresolved variable is an error, not an empty string.

## Canonical JSON (what the engine consumes)

The engine never reads TOML directly: TOML files are compiled into this document.
`efair --config config.json` provides it by hand and skips the TOML step.

```json
{
  "version": 1,
  "environment": {
    "name": "int",
    "variables": { "base_url": "https://api.int.example.com", "api_version": "v2" },
    "secrets": { "api_token": { "env": "EFAIR_INT_API_TOKEN" } }
  },
  "collections": [
    {
      "name": "Users",
      "id": "users",
      "defaults": {
        "base_url": "{{base_url}}/{{api_version}}",
        "headers": { "Authorization": "Bearer {{api_token}}" }
      },
      "placeholders": { "page_size": 20 },
      "requests": [
        {
          "id": "create-user",
          "name": "Create user",
          "method": "POST",
          "url": "{{base_url}}/users",
          "headers": { "Content-Type": "application/json" },
          "query": { "notify": "true" },
          "body": { "type": "json", "content": "{ \"name\": \"{{name}}\" }" },
          "iterate": { "dataset": "example.csv" },
          "assert": [{ "status": 201 }]
        }
      ]
    }
  ]
}
```

## Open questions

- Format of the `file` source: dotenv (`KEY=value`) only, or also TOML?
- With `-i`, should all missing secrets (not only `prompt` ones) be asked on the terminal, or strictly `prompt` ones?
- `--no-errors`: an unresolved variable or a missing secret turned into a warning still has no value. What does the request get: the literal `{{name}}`, an empty string (which contradicts "never an empty string"), or is that request skipped?
- Is the exit status successful with `--no-errors`? Its errors become warnings, so no error ever appeared. Proposed: yes, 0.
- If both `--no-errors` and `--error-on-empty` / `--error-on-blank` (or the `error_on_*` settings) are active, which wins? Proposed: the explicit flag of the run, `--no-errors`.
- Should `--no-errors` / `--no-error-exit` also exist as settings in `efair.toml`?
- Which keys does `[general]` define exactly (beyond `base_url`, `api_version`, `timeout_ms`)?
- Collection example: `[defaults] base_url = "{{base_url}}/{{api_version}}"` redeclares a reserved `[general]` name and refers to itself. What should a collection-level base URL be called (e.g. `path_prefix`)?
- If the same name has a placeholder in both the request and the collection, the request (more specific) wins. Is that right?
- Does a request declare its placeholders with the same `[placeholders]` section as the collection?
- Can the `fields` level also be fed from the CLI (e.g. `--field name=value`), not only from the CSV row?
- Scripts: is `efair.parameter` the final name, and which other methods does it have besides `get`, `update` and `set` (`has`, `unset`)? Sandbox rules (files, network) in CI?
- Per-level accessors: what does `efair.field.get("x")` do when `x` is not in that level (error, like `parameter.get`, or `undefined`)? Do they also have `update`, which would then change that level only?
- Level 0 (`parameter`): if `set` overrides a secret (e.g. a fresh `jwt` from a login), should the new value stay masked? Proposed: masked whenever the name resolves to a secret at a lower level, or through an explicit option.
- May `update` and `set` target the reserved `[general]` names (e.g. `timeout_ms`), or are those read-only for scripts?
- Is there a way to remove a level-0 value (`efair.parameter.unset`)?
- In the timestamp of an older backup (`users.csv.YYYY_MM_DD-HH_mm_ss.bak`), is the time that of the rename, or the last-modified time of that backup? Proposed: the rename time, which is always available and cannot collide with itself.
- Is there a `bak_toml` setting for the TOML files (variables, placeholders) that `change` rewrites? Which default?
- With `bak_csv = false` (or `bak_env = true`), what exactly changes: does the CSV still go through the copy-and-rename step, only without keeping the `.bak`? Does a backup of a `.env` use the same `.bak` / timestamp naming?
- With `--param-changes-allowed`, what does plain `change` do when the name resolves to a secret: fail, or warn and behave as `update` (in memory), pointing to `changeEvenIfSecret`? Proposed: warn and behave as `update`, like the other refused cases.
- The GUI has no flags: does it just follow `param_changes_allowed`, or does it also ask for confirmation before the first change of a run?
- If both `--param-changes-allowed` and `--param-changes-not-allowed` are given in the same command, which wins? Proposed: an error.
- When `change` rewrites a TOML file, comments and formatting must be preserved (it needs a format-preserving TOML editor). Is that a hard requirement?
- After `change`, does the value in memory for the current run change too (so a later `get` sees it)? Proposed: yes.
- Are the reserved `[general]` names also reserved for CSV columns and placeholders (a CSV column called `base_url` would be an error)?
- Should the CLI warn when a `[secrets]` entry shadows a `[variables]` entry of the same name, even though it is allowed?
- Must a sideloaded file repeat its `[variables]` / `[secrets]` header, or can its keys be bare?
- May `env.toml` also hold `[general]` / `[variables]` / `[secrets]` sections of its own, applied last?
- What is `environments/.generated/` (cached canonical JSON?), and should it be git-ignored?
- Should `.env` files be added to the workspace `.gitignore` automatically?
- Should an implicit sideload file that does not exist be silently ignored (current proposal), or warned about?
- Should variables be able to reference other variables in the same `[variables]`, and secrets in `{{...}}` (masking the result)?
- In the canonical JSON, should `general` and `variables` stay as two separate objects (as in the TOML)?
- Are `version` fields per file necessary, or only in `efair.toml`?
- Inline CSV rows in TOML for tiny datasets?
- Request chaining (extract a value from one response into the next)?
- Request IDs are `<collection>/<file name without .req.toml>` in a workspace-level run, and just `<file name>` in a collection-level run (`ignore = ["list-users"]`). Is that the rule? In a workspace-level run, would `ignore` need the `users/` prefix?
- Run scripts run around each listed request: around every iteration of it, or once per request? In which order against the collection and request scripts (proposed: run, then collection, then request before sending, and the reverse afterwards)?
- Should the conventions of both kinds of run be the same (e.g. `<run>/<collection>/<request>.prereq.js` for the workspace-level one), instead of explicit `[scripts]` there?
- Datasets are looked up first in the collection's `datasets/`, then in the workspace `datasets/` (proposed). And should the run, not the request, choose the dataset (`create-user.req.toml` points to `multicollection-example.csv`, made for a workspace run)?
- A run at workspace level and one inside a collection may share a name: how are they addressed on the command line (`efair run users/example-test` and `efair run multicollection-test`?), and which wins on a clash?
- In a workspace-level run, which requests run (all of each collection, or only the listed ones) and in what order across collections?
- `posreq` looks like a short form of `postreq`: is it intended?
- `[defaults]` in a run file means "environment and collection to use", while `[defaults]` in `collection.toml` means "settings applied to every request". Same name, two meanings: rename one?
- Which command line runs it (`efair run users/example-test`?), and which flags replace `[defaults]` (`--env`, `--collection`)?
- More `[success]` keys beyond `max_failures` and `ignore` (percentages, timing)?
