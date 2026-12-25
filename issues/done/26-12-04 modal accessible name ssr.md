Давать `Dialog` и `Drawer` доступное имя в серверной разметке, как в Webawesome 3.14 (#2846).

Сейчас `aria-labelledby` на `<dialog>` ставится только на клиенте (`label_by_title` в `crates/web/src/util/modal.rs`): до инициализации WASM и без неё диалог безымянный. Upstream рендерит `aria-labelledby="title"`, когда есть шапка с заголовком, и `aria-label`, когда шапки нет (`without-header`), прямо в разметке.

- Заголовок (`DialogTitle`/`DrawerTitle`) рендерится дочерним компонентом, а `id` заголовка модальному окну при рендере неизвестен — нужно решить, как их связать: производный `id` заголовка от `id` окна, явный проп или иное. Учесть шапку в режиме `bare`, где заголовок компонуется вручную.
- Для окна без шапки — проп с текстом для `aria-label`.
- Клиентский `label_by_title` оставить как запасной путь: он не трогает окно, у которого имя уже есть.
- Обновить снапшот-тесты `tests/dialog.rs`, `tests/drawer.rs`.

---

● `Dialog` и `Drawer` получают доступное имя в серверной разметке. В браузере не проверено — рабочего браузера в окружении нет.

## Решение: явные пропы, без производного `id`

- `Dialog`/`Drawer`: `aria_labelledby` — id элемента с заголовком, `aria_label` — имя окна без шапки.
- `DialogHeader`/`DrawerHeader`: `title_id` — id заголовка, который шапка рендерит сама. В режиме `bare` он ни на что не влияет: id ставится на `DialogTitle`/`DrawerTitle` напрямую.

```rust
<Dialog id="settings" aria_labelledby="settings-title">
    <DialogHeader title_id="settings-title">"Settings"</DialogHeader>
</Dialog>
```

Производный id (`{id}-title` от id окна) отвергнут: окно рендерит детей как непрозрачный `&dyn Renderable` и не знает, есть ли в нём заголовок, а заголовок не знает id окна — контекста между компонентами в hypertext нет. Автоматический `aria-labelledby="{id}-title"` давал бы ссылку в никуда у окон без шапки и всё равно требовал бы вручную проставить тот же id заголовку. Цена явного варианта — id пишется дважды.

## Что изменено

- `crates/lib/src/layout/dialog.rs`, `drawer.rs` — пропы и атрибуты `aria-labelledby`/`aria-label` на `<dialog>`; описание связки в doc-комментариях.
- `crates/web/src/util/modal.rs` не тронут: `label_by_title` и раньше пропускал окно, у которого имя уже есть, и остаётся запасным путём для окон, не назвавших себя в разметке.
- Тесты: `named_by_title` (обычная и `bare` шапка дают одинаковую разметку) и `named_without_header` в `tests/dialog.rs` и `tests/drawer.rs`. Существующие снапшоты не изменились — без новых пропов разметка прежняя.
- Галерея (`/dialog`, `/drawer`): обзорный пример и пример Header Actions называют окно в разметке; пример Without a Header использует `aria_label` (у Dialog вместо `attrs!["aria-label" = …]`, у Drawer имени не было вовсе); добавлен абзац о доступном имени. Остальные примеры оставлены на клиентский запасной путь.

## Проверка

`cargo +nightly fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (202 теста) — чисто; `cargo make client` собирается.

Посмотреть в галерее: у `#dialog-overview` и `#drawer-overview` в исходной разметке есть `aria-labelledby`, указывающий на существующий `h2`; у окон из остальных примеров `aria-labelledby` появляется после загрузки, как раньше; окна без шапки объявляются скринридером по `aria-label`.
