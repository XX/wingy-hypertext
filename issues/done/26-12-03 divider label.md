Добавить в `Divider` подпись, как в Webawesome 3.14 (#2830, `tmp/webawesome/packages/webawesome/src/components/divider/`).

- Подпись — `children` компонента. С подписью линия разделителя уступает место двум линиям по бокам от неё (`::before`/`::after`), сам элемент становится `flex` (вертикальный — `inline-flex` в колонку).
- Положение подписи: `start` | `center` (по умолчанию) | `end`. У `start`/`end` линия со стороны края имеет длину `--label-offset` (по умолчанию 0).
- Кастомные свойства: `--label-spacing` (по умолчанию `--wa-space-s`) — зазор между подписью и линиями, `--label-offset`.
- Оформление подписи: `--wa-color-text-quiet`, `--wa-font-size-s`, `--wa-line-height-condensed`, по центру; подпись может содержать иконку (`gap: --wa-space-2xs`).
- Доступность: дети `role="separator"` презентационны, поэтому текст подписи нужно выставить как `aria-label` разделителя — в upstream это делает JS по `slotchange`; у нас текст детей на сервере неизвестен, поэтому нужен либо явный проп, либо выставление на клиенте. Явно заданный `aria-label` имеет приоритет.
- У upstream атрибут `with-label` нужен только для SSR (нет `:has-slotted`); у нас наличие подписи известно при рендере — достаточно класса.
- Стили — в `webassets/style/layouts/divider.css`, имена классов — в `crates/lib/src/class.rs`; добавить снапшот-тесты и примеры в галерею (`examples/client/src/layout/divider.rs`). Разделители внутри Dropdown (`.dropdown-menu .divider`) не должны измениться.

---

● Подпись у `Divider` реализована; в браузере не проверена — рабочего браузера в окружении нет.

## Что сделано

- **`crates/lib/src/layout/divider.rs`** — `children` стали подписью; новые пропы `label_placement` (`DividerLabelPlacement::{Start, Center, End}`, по умолчанию `Center`) и `aria_label`. С подписью разделитель получает класс `with-label` (плюс `label-start`/`label-end`), а подпись оборачивается в `<span class="divider-label">`. Без детей разметка прежняя, `label_placement` тогда ни на что не влияет.
- **`webassets/style/layouts/divider.css`** — порт стилей upstream на классах: бордер уступает место двум линиям `::before`/`::after`, `--label-spacing`, `--label-offset`, оформление `.divider-label`. Правила для Dropdown и Select (`--spacing`) не тронуты.
- **`crates/web/src/layout/divider.rs`** — `init_dividers()`: называет размеченный подписью разделитель её текстом через `aria-label`. Имя, заданное в разметке (`aria_label`), не трогает; подпись без текста (иконка) имени не даёт. Повторный запуск безопасен: своё имя помечается `data-named-by-label` и пересчитывается. Подключено в `reinit()` галереи.
- **`crates/lib/src/class.rs`** — `DIVIDER_LABEL`, `WITH_LABEL`, `LABEL_START`, `LABEL_END`, `FLEX_NOWRAP` (утилита `wa-flex-nowrap` была в стилях, но без константы).
- **Тесты** — четыре новых в `tests/divider.rs`: подпись в обеих ориентациях, размещение, размещение без подписи, доступное имя.
- **Галерея** — разделы Label, Label Placement, Label Spacing, Decorative Labels в `examples/client/src/layout/divider.rs`.

## Решения

- **Доступное имя — и проп, и клиент.** Текст детей при рендере неизвестен (`&dyn Renderable`), а без имени `<Divider>"or"</Divider>` молча оставался бы безымянным для скринридера. Поэтому по умолчанию имя ставит клиент, как у upstream по `slotchange`, а `aria_label` даёт его прямо в разметке — для страниц без WASM или когда имя должно отличаться от подписи.
- **`with-label` — класс, а не проп.** У upstream атрибут нужен только для SSR; у нас наличие подписи известно при рендере.
- **`children: Option<&dyn Renderable>`**, как у `ButtonGroup` и `DialogHeader`: тип `Divider<'a>` не получил параметра, существующие вызовы (`Dropdown`, `ColorSchemeSelector`, галерея) не изменились.
- **Декоративный пример** использует `Star` вместо логотипа Web Awesome из `brands`.

## Проверка

`cargo +nightly fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (198 тестов) — чисто; `cargo make client` собирается.

Посмотреть в галерее (`/divider`): подпись по центру и у краёв, `--label-offset: 4rem`, вертикальный разделитель с «vs» между карточками (линии должны тянуться на высоту карточек), иконки; в инспекторе — `aria-label="or"` на разделителе после загрузки; разделители в меню Dropdown и в списке Select — без изменений.
