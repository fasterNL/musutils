# Contributing

Thanks for contributing to `musutils`. The crate has one public API per module. Source modules live directly under `src/<module>/`, and each module is enabled by its matching Cargo feature.

## Development

- Keep optional dependencies behind the feature that needs them.
- `types` depends on `color`; other modules should remain independent unless there is a clear reason to add a dependency.
- Add or update integration tests in `tests/` and public API docs in `docs/pages/modules/`.
- Update the MkDocs navigation when adding a documentation page.
- Avoid adding compatibility aliases without a concrete downstream need.

Run the full checks before submitting:

```sh
cargo fmt --all
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
```

`make check` runs the test, formatting, and Clippy checks.

## Вклад в проект

Спасибо за вклад в `musutils`. Для каждого модуля существует один публичный API. Исходники находятся в `src/<модуль>/`, а модуль включается одноимённой Cargo feature.

- Необязательные зависимости должны оставаться за соответствующими features.
- `types` зависит от `color`; остальные модули по возможности независимы.
- Добавляйте или обновляйте интеграционные тесты в `tests/` и документацию публичного API в `docs/pages/modules/`.
- При добавлении страницы документации обновляйте навигацию MkDocs.
- Не добавляйте совместимые псевдонимы без конкретной необходимости в downstream-коде.

Перед отправкой изменений выполните `cargo fmt --all`, `cargo test --all-features` и `cargo clippy --all-targets --all-features -- -D warnings`. Команда `make check` запускает эти проверки.
