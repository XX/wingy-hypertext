Привести проект в соответствие с изменениями Webawesome 3.13–3.16 (`tmp/webawesome`: `f1981f73d` → `605f941bf`, 3.16.0 + несколько коммитов). Обновление не должно ломать собственные разработки проекта.

## 1. Синхронизация `webassets/style/common/`

- [x] `native.css` — взять целиком: новый `<kbd>` (`@font-face wa-kbd-symbols`, `--kbd-*`, вложенные комбинации), `padding-block-start` у `::details-content` (#2973).
- [x] `utilities/layout.css` (#2847) — `> *` → `> :not(:where(dialog, [popover]))`.
- [x] `themes/*.css` — токены `--wa-color-scheme`, `--wa-color-overlay-media`; сохранить `.page` вместо `wa-page` в `default.css`.

## 2. Стили компонентов

- [x] `layouts/accordion.css` (#2965, #2992) — вес триггера, цвет панели, `padding` контента, цвет линий между элементами у `filled-outlined`.
- [x] `layouts/details.css` + `crates/web/src/util/collapse.rs` (#2965) — `--wa-transition-easing` вместо `linear`.
- [x] `components/checkbox_group.css` (#2964) — вертикальный `gap` 0.5em → 0.75em.
- [x] `layouts/dialog.css`, `layouts/drawer.css` (#3021) — `--backdrop-color`.
- [x] `components/input.css` (#2971) — инлайн-паддинг с `.text-field` на `.control`.
- [x] `components/select.css` — `caret-color: transparent` у `.display-input` (#3078); `border-radius` тегов без `pill`.
- [ ] `components/dropdown.css` (#2958) — проверить выравнивание пунктов с галочкой и без (у upstream отступ галочки -1.5em → -1.75em, но там `wa-icon` шириной 1.25em, у нас голый svg).

## 3. Поведение и разметка

- [x] Slider (`crates/web/src/component/slider.rs`): сетка шагов от `min` (#2953); `max` вне сетки шагов (#3107); захват указателя при перетаскивании (#2984).
- [x] CopyButton (`crates/web/src/component/copy_button.rs`, #2911) — не копировать строку `from`, если целевой элемент не найден.
- [x] Dropdown (`crates/lib/src/component/dropdown.rs`, #2969) — `auto_size` `Vertical` → `Both`.
- [x] ButtonGroup (#2923) — убрать `aria-orientation` (невалиден для `role="group"`).
- [ ] Dropdown — прогнать в галерее сценарии фиксов upstream 3.15–3.16 (#3059, #3061, #3071, #2877, #2886): фокус в подменю, стек подменю, фокус триггера после [Escape].

## 4. Отдельными задачами

- Divider с подписью (#2830): `with-label`, `label-placement`, `--label-spacing`, `--label-offset`.
- Доступное имя Dialog/Drawer в SSR-разметке (сейчас `aria-labelledby` ставится только на клиенте, `modal.rs`).

---

● Выполнены пункты 1–3, кроме двух проверок Dropdown, для которых нужен браузер.

## Что изменено

- `common/native.css`, `common/utilities/layout.css`, `common/themes/awesome.css`, `common/themes/shoelace.css` — скопированы из upstream дословно; `common/themes/default.css` — скопирован с сохранением `.page` вместо `wa-page` (единственное отличие от upstream).
- `layouts/accordion.css` — у триггера убран `font-weight: semibold`, у панели — `color: text-quiet`, `padding` контента `var(--spacing)` со всех сторон, у `filled-outlined` линии между элементами `--wa-color-neutral-border-quiet`.
- `layouts/details.css` — `--easing: var(--wa-transition-easing)`; `crates/web/src/util/collapse.rs` — запасное значение `ease` вместо `linear` (как в upstream).
- `components/checkbox_group.css` — вертикальный `gap` 0.75em.
- `layouts/dialog.css`, `layouts/drawer.css` — `--backdrop-color`.
- `components/input.css` — инлайн-паддинг перенесён с `.text-field` на `.control`.
- `components/select.css` — `caret-color: transparent` у `.display-input`; `border-radius: var(--wa-border-radius-s)` у тегов без `pill`.
- `crates/web/src/component/slider.rs` — сетка шагов считается от `min`; значение ограничено наибольшим шагом сетки, не превышающим `max` (`max_on_step`); точность округления учитывает дробную часть `min`; при нажатии указатель захватывается (`setPointerCapture`).
- `crates/web/src/component/copy_button.rs` — если элемент из `from` не найден, показывается ошибка и ничего не копируется.
- `crates/lib/src/component/dropdown.rs` — `auto_size=Both`; `crates/lib/src/component/button_group.rs` — убран `aria-orientation`; обновлены снапшоты в `tests/dropdown.rs`, `tests/button_group.rs`.

## Как проверялось

`cargo +nightly fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (194 теста) — чисто; `cargo make client` собирается.

**В браузере не проверено ничего.** В этом окружении не запустился ни один браузер: `chromium-browser` и `firefox` — заглушки неустановленных snap-пакетов, WebKitGTK (`tmp/context-menu-verify/drive.py`) падает с segfault при создании `WebView`. Сценарий проверки написан, но ни разу не выполнялся и сам может содержать ошибки: `tmp/wa316-verify/test.js`, запуск —
`python3 tmp/context-menu-verify/drive.py http://127.0.0.1:9080/<страница> tmp/wa316-verify/test.js` для страниц
`slider accordion details checkbox-group dialog drawer input select button-group copy-button dropdown`.

## Осталось

- Проверить всё перечисленное в галерее; особенно `input.css` (перенос паддинга затрагивает все поля) и захват указателя у Slider (фокус и тултип при перетаскивании).
- Два незакрытых пункта по Dropdown: выравнивание пунктов с галочкой и прогон сценариев upstream 3.15–3.16.
- Замечено попутно, не трогал: `CheckboxGroup` тоже рендерит `aria-orientation` на `role="group"`; у upstream его там нет.

 Задача заведена в  issues/update after 3.16.md , правки из пунктов 1–3 внесены, но в браузере ничего не проверено.  chromium-browser  и  firefox  здесь оказались заглушками неустановленных snap-пакетов, а
 WebKitGTK падает с segfault при создании  WebView . Пройдены только  fmt ,  clippy ,  cargo test  (194 теста) и сборка  cargo make client .

 Что сделано:

   •  common/ :  native.css ,  utilities/layout.css  и три темы взяты из upstream; в  themes/default.css  сохранён  .page  вместо  wa-page .
   • Accordion: обычный вес триггера, цвет панели не приглушён,  padding  контента со всех сторон, цвет линий у  filled-outlined .
   • Details: анимация идёт с  --wa-transition-easing ; запасное значение в  collapse.rs  теперь  ease .
   • Checkbox group: вертикальный  gap  0.75em.
   • Dialog, Drawer: переменная  --backdrop-color .
   • Input: инлайн-паддинг перенесён с  .text-field  на  .control .
   • Select:  caret-color: transparent  у  .display-input , малый радиус у тегов без  pill .
   • Slider: сетка шагов считается от  min , значение не выходит за последний шаг сетки до  max , указатель захватывается при нажатии.
   • CopyButton: если элемент из  from  не найден, показывается ошибка и ничего не копируется.
   • Dropdown:  auto_size=Both .
   • ButtonGroup: убран  aria-orientation ; снапшоты в тестах обновлены.

 Что осталось:

   • Проверка в галерее. Рискованнее всего перенос паддинга в  input.css  (затрагивает все поля) и захват указателя у Slider (фокус и тултип при перетаскивании).
   • Два пункта по Dropdown, оба требуют браузера: выравнивание пунктов с галочкой и без, и прогон сценариев upstream 3.15–3.16 (фокус в подменю, переоткрытие во время hide, фокус триггера после Escape).
   • Divider с подписью и доступное имя Dialog/Drawer в SSR-разметке вынесены в задаче в раздел «отдельными задачами», не делал.

 Попутно заметил:  CheckboxGroup  тоже рендерит  aria-orientation  на  role="group" , у upstream его там нет. Не трогал.

 Сценарий проверки лежит в  tmp/wa316-verify/test.js , но ни разу не выполнялся и сам может содержать ошибки. Команда запуска и список страниц записаны в файле задачи. Запуск вне песочницы вы разрешили, но
 WebKit упал так же. Если знаете, как здесь поднять браузер, прогоню сам.

---

Убрал aria-orientation у CheckboxGroup, этот параметр вообще нужен? Проверил всё визуально. Вроде бы есть проблема анимации при закрытии Details: в самом конце сворачивания иногда заметен рывок - до него идёт плавное движение и вконц как уступ или небольшой прыжок в закрытое состояние. У WA такого не поведения не заметил.

---

Убрал aria-orientation у CheckboxGroup. Есть проблема анимации при закрытии Details: в самом конце сворачивания заметен рывок.

● Рывок внесён этим же обновлением и исправлен.

Новый `native.css` (#2973) добавляет `details[open]::details-content { padding-block-start: var(--wa-space-m) }`. У нашего `.details` это правило не было перекрыто: отступ лежит снаружи анимируемого `.details-body`, поэтому не сворачивается вместе с ним и пропадает разом, когда в конце анимации снимается атрибут `open`. Он же добавлял лишний отступ над контентом раскрытого Details.

- `layouts/details.css` — `.details::details-content { padding: 0 }`.
- `tests/checkbox.rs` — снапшоты `CheckboxGroup` обновлены под снятый `aria-orientation`.

`fmt`, `clippy`, `cargo test` (194 теста) — чисто. В браузере не проверено.

 Рывок в Details внёс я этим же обновлением, исправил; в браузере исправление не проверено — посмотрите, пожалуйста, ещё раз.

 Details. Новый  native.css  добавляет открытому  <details>  отступ  padding-block-start  на  ::details-content . У нашего  .details  он не был перекрыт и лежал снаружи анимируемого тела. Поэтому он не
 сворачивался вместе с ним и исчезал разом в конце, когда снимается атрибут  open  — это и есть уступ. Он же давал лишний отступ над контентом в раскрытом состоянии. В  layouts/details.css  добавлено  .detail
 s::details-content { padding: 0 } .

  aria-orientation  у CheckboxGroup. Не нужен, вы убрали правильно: для  role="group"  этот атрибут не определён, и у upstream его там нет. У  RadioGroup  он остаётся законно:  radiogroup  его поддерживает, и
 upstream его рендерит. Проп  orientation  у CheckboxGroup по-прежнему нужен — он даёт класс  horizontal / vertical  для раскладки.

 После вашей правки падали четыре снапшот-теста в  tests/checkbox.rs  — обновил их.  fmt ,  clippy  и  cargo test  (194 теста) проходят.

 Оба изменения дописаны в  issues/update after 3.16.md .

---

