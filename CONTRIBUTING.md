# Contributing to Combox

Thank you for helping improve **Combox**! Contributions of all kinds are welcome — bug fixes, features, documentation, and translations.

## Development setup

See [README.md](README.md) for OS prerequisites.

```bash
task dev     # run in development mode on the current OS
task check   # verify Rust compilation
```

If you don't use `task`, run `cargo run` or `cargo check` inside `src-tauri/`.

## Adding a new translation

Translations live in a single file: **`src/i18n.js`**. You do **not** need to edit any Rust code.

1. Open `src/i18n.js`.
2. Copy the `en` object inside `TRANSLATIONS` under a new language code (e.g. `es`, `fr`, `de`).
3. Set `label` to the short text shown on the language button (e.g. `"ES"`).
4. Translate all string values (missing keys automatically fall back to `en`).
5. Run `task dev` and click the language button in the **+** panel to verify your translation.

Example:

```js
es: {
  label: "ES",
  servicesAria: "Servicios",
  search: "Buscar",
  // ...copy remaining keys from `en`
},
```

## Adding a new service preset

Presets and their flat SVG icons live in a single file: **`src/presets.js`**. You do **not** need to edit any Rust code.

1. Add a crisp flat SVG icon under `SERVICE_ICONS`.
2. Add a preset entry to `PRESETS` with `key`, `category` (`"messaging"`, `"email"`, `"work"`, or `"ai"`), `icon`, `name`, `short_label`, `url`, and `allowed_hosts`.
3. Optionally add its domain matching rule to `inferIconKey` in `src/main.js`.

## Pull requests

- Keep changes focused and small.
- Run `task check` before opening a PR.
- Write commit messages and documentation in English.
