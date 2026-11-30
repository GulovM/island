# Changelog

Формат — [Keep a Changelog](https://keepachangelog.com/ru/1.1.0/), версии — [SemVer](https://semver.org/lang/ru/).

## [Unreleased]

### RU

- Вкладка «Управление» → Аудио: в выпадающем списке под устройствами вывода появился микшер «Приложения» — ползунок громкости и кнопка звука для каждой программы, которая выводит звук, и для системных звуков.
- Превью скриншота: после `PrtSc` или `Win+Shift+S` снимок показывается в капсуле под чёлкой с кнопками «Сохранить» (копия в «Изображения\Screenshots» и показ в Проводнике), «В быстрый доступ» и ×; миниатюру можно перетащить наружу, клик открывает снимок. Переключатель «Превью скриншота» в Настройках → Система, ключ `screenshot_preview`.
- Пипетка цвета: пункт в меню трея, плитка «Пипетка» на вкладке «Управление» и ключ `picker_hotkey`. Тост показывает цвет под курсором, клик копирует `#RRGGBB` и добавляет его в историю буфера, `Esc` или правый клик отменяют выбор; через минуту пипетка закрывается сама.
- Bluetooth-наушники: при подключении наушников или колонки, сообщающих заряд, показывается короткое уведомление с процентом, а в списке Bluetooth у подключённых устройств виден заряд. Переключатель «Заряд наушников при подключении», ключ `headset_battery`.
- Вкладка «Сегодня» → «Курсы валют»: новый виджет с официальным курсом Нацбанка Таджикистана к сомони (одна валюта, список или три в ряд) и стрелкой изменения к прошлому дню; валюты — ключ `rates`, обновление не чаще раза в три часа и только пока виджет на экране.

### EN

- Controls → Audio: the dropdown now has an "Apps" mixer below the output devices — a volume slider and mute button for every program that plays sound, plus system sounds.
- Screenshot preview: after `PrtSc` or `Win+Shift+S` the capture appears in a capsule under the notch with "Save" (a copy in "Pictures\Screenshots", revealed in Explorer), "Add to Quick Access" and ×; drag the thumbnail out or click it to open the image. Toggle "Screenshot preview" in Settings → System, key `screenshot_preview`.
- Color picker: tray menu item, a "Color picker" tile on the Controls tab and the `picker_hotkey` key. A toast shows the color under the cursor; clicking copies `#RRGGBB` and adds it to clipboard history, `Esc` or right-click cancels; the picker closes itself after a minute.
- Bluetooth headphones: connecting headphones or a speaker that reports its battery shows a short toast with the percentage, and connected devices show their battery in the Bluetooth list. Toggle "Headphone battery on connect", key `headset_battery`.
- Today → Exchange rates: a new widget with the official National Bank of Tajikistan rate to the somoni (one currency, a list, or three in a row) and a day-over-day arrow; currencies via the `rates` key, refreshed at most every three hours and only while the widget is visible.

## [1.10.0] — 2026-11-23

### RU

- Свёрнутый остров → Таймер: любой активный или поставленный на паузу таймер (обычный и Помодоро) теперь вылетает отдельной вытянутой каплей справа от чёлки с жидкой перемычкой и упругой деформацией; сохранены цвета фаз (белый текст на оранжевом и коралловом, контрастный на зелёном) и приглушение на паузе без лишних пробуждений CPU, а клик по капле раскрывает остров прямо на вкладку с таймером.
- Виджет «Таймер»: для оранжевой кнопки «Старт / Пауза» во всех размерах используется белый цвет иконки и подписи.
- Игры в borderless fullscreen: остров теперь скрывается не только в эксклюзивном D3D, но и в полноэкранном режиме без рамок (`QUNS_BUSY`), не реагируя на обычные приложения, терминалы и оверлеи переключения задач.
- Вкладка «Управление» → Плеер: перемотка трека при перетаскивании ползунка теперь отправляется только после отпускания кнопки мыши.
- Вкладка «Управление» → Списки: выпадающие списки Wi-Fi, Bluetooth и аудио привязываются к вызвавшему виджету (раскрываются под ним или над ним без удлинения острова и скрытия источника) и подстраиваются под размер острова с прокруткой; адаптирована и форма пароля.
- Вкладка «Управление» → Wi-Fi и Bluetooth: при объединении дубликатов Wi-Fi запись с сохранённым профилем всегда имеет приоритет; в список Bluetooth добавлены сопряжённые BLE-устройства и подсказка для не-аудио устройств.
- Вкладка «Управление» → Энергосбережение: переключение теперь обновляет оба порога (AC и DC) и работает как при питании от сети, так и на ПК без батареи в Windows 11 24H2+.

### EN

- Collapsed island → Timer: any running or paused timer (standard and Pomodoro) now detaches to the right of the notch as an elongated pill droplet with a liquid bridge and squash-and-stretch animation; phase colors (white text on orange/coral, high-contrast on green) and pause dimming are preserved with zero idle CPU wakeups, and clicking the droplet expands directly onto the timer tab.
- Timer widget: switched the orange Start/Pause button foreground (icon and label) to white across all widget sizes.
- Borderless fullscreen games: the island now hides not only for exclusive D3D, but also for borderless fullscreen games (`QUNS_BUSY`), while still ignoring regular apps, terminals, and task-switcher overlays.
- Controls → Media player: dragging the seek bar now dispatches the seek command only after releasing the mouse button.
- Controls → Dropdowns: the Wi-Fi/Bluetooth/audio dropdown anchors to its triggering widget (opening below or above when at the bottom without elongating the island or hiding the widget) and adapts its size with scrolling alongside the Wi-Fi password form.
- Controls → Wi-Fi & Bluetooth: saved Wi-Fi profiles always take precedence when deduplicating SSIDs; paired BLE devices are included alongside classic Bluetooth devices with a Settings hint for non-audio devices.
- Controls → Energy Saver: toggling now updates both AC and DC thresholds so it works on AC power and on desktop PCs without a battery on Windows 11 24H2+.

## [1.9.1] — 2026-11-19

### RU

- Поля ввода: добавлена навигация по словам через `Ctrl+←` / `Ctrl+→` (и выделение по словам через `Ctrl+Shift+←` / `Ctrl+Shift+→`) во всех текстовых полях; в полях пароля курсор переходит в начало или конец без раскрытия границ слов.
- Виджет «Задачи»: недобавленный черновик новой задачи (текст и выбранная важность) теперь сохраняется при сворачивании острова, а само поле задач не мешает автосворачиванию острова при уводе курсора и корректно сворачивается при потере фокуса кликом в другое окно (`WM_KILLFOCUS`).
- Настройки → Уведомления: предупреждение «Требуется перезагрузка» под «Всплывающие уведомления» теперь показывается только когда опция изменена относительно состояния при старте сеанса Windows, пропадает при возврате к исходному значению до перезагрузки и автоматически сбрасывается после перезагрузки или завершения работы ОС.
- Вкладка «Управление»: стартовая раскладка при первой установке расширена до 9×4 без пустого места справа, не затрагивая уже сохранённые пользовательские раскладки.
- Свёрнутый остров: убран значок молнии у иконки батареи при питании от сети.

### EN

- Text fields: added word-by-word cursor navigation via `Ctrl+←` / `Ctrl+→` (and word selection via `Ctrl+Shift+←` / `Ctrl+Shift+→`) across all text input fields; password fields jump directly to start/end without revealing word boundaries.
- Tasks widget: unsaved new-task drafts (text and chosen priority) now persist when the island collapses, while the tasks field no longer blocks auto-collapse on cursor leave and collapses reliably when clicking into another window (`WM_KILLFOCUS`).
- Settings → Notifications: the "Restart required" hint under "Popup notifications" now appears only when the setting differs from its initial state in the current Windows session, clears if toggled back before rebooting, and resets automatically after a restart or shutdown.
- Controls tab: expanded the default layout for fresh installs to 9×4 without trailing empty space, while preserving existing user layouts.
- Collapsed island: removed the lightning bolt indicator from the battery icon when plugged in.

## [1.9.0] — 2026-11-18

### RU

- Буфер обмена и «Быстрый доступ»: добавлен мультивыбор записей (`Ctrl+клик`, `Shift+клик`), пакетное копирование (`Ctrl+C`), закрепление (`Ctrl+P`), удаление (`Del`) и перетаскивание наружу как из «Быстрого доступа», так и из истории «Буфера».
- Файлы в буфере (`CF_HDROP`): скопированные в Проводнике файлы попадают в историю; копирование файлов любого формата и картинок (`CF_HDROP` + `CF_DIB`) кладёт их в буфер Windows для вставки в папки и мессенджеры; `Enter` открывает файлы и ссылки в «Быстром доступе».
- Внешнее перетаскивание: при начале перетаскивания файла, ссылки или текста в любом окне Windows на острове сразу появляется подсказка «Добавить в быстрый доступ».
- Сворачивание и фокус: `Esc`, повторное нажатие глобальной горячей клавиши активной вкладки, клик вне острова, а также копирование, открытие или перетаскивание наружу сворачивают остров и возвращают фокус прежнему окну; при открытии горячей клавишей остров ждёт захода курсора.
- Скриншоты: опция «Прятать свёрнутый остров при скриншоте» скрывает по `PrtSc` и `Win+Shift+S` только свёрнутую чёлку, оставляя раскрытый остров на снимке.
- Уведомления: центр уведомлений и всплывающие капсулы переведены на шрифт `Inter` (с резервным системным шрифтом) и выделяют заголовок уведомления полужирным (`Semi Bold`).
- Документация и лицензия: добавлен английский `README.en.md` с переключателем языков и обновлены условия авторского права, запрета коммерческого использования, обязательной атрибуции форков и защиты названия и логотипа Kite Island.

### EN

- Clipboard & Quick Access: added multi-selection (`Ctrl+Click`, `Shift+Click`), batch copy (`Ctrl+C`), pin (`Ctrl+P`), delete (`Del`), and dragging items out from both Quick Access and Clipboard history.
- Clipboard files (`CF_HDROP`): files copied in Explorer are recorded in history; copying files of any format or images (`CF_HDROP` + `CF_DIB`) puts them onto the Windows clipboard for pasting into Explorer and messengers; `Enter` opens files and links in Quick Access.
- External drag indicator: starting to drag a file, link, or text anywhere in Windows immediately shows the "Add to Quick Access" drop hint on the island.
- Collapse & focus UX: `Esc`, pressing the active tab's global hotkey again, clicking outside, or completing a copy/open/drag-out action collapses the island and restores focus to the previous window; hotkey-opened islands wait until the cursor enters and leaves.
- Screenshots: "Hide collapsed island on screenshot" hides only the collapsed notch on `PrtSc` and `Win+Shift+S`, keeping the expanded island visible on screenshots.
- Notifications: Notification Center and popup capsules now use `Inter` typography (falling back to the system UI font) with `Semi Bold` emphasis on notification titles.
- Documentation & license: added English `README.en.md` with a language switcher and updated copyright, non-commercial license, fork attribution, and Kite Island brand/logo protection terms.

## [1.8.0] — 2026-11-17

### RU

- Вкладка «Сегодня» → Таймер: добавлен режим Помодоро («Обычный таймер» / «Помодоро») с настраиваемой длительностью фокуса (1–120 мин) и отдыха (1–60 мин), числом циклов (1–12), автоматическим переключением фаз, пропуском этапа, шкалой прогресса и цветовой индикацией в свёрнутом острове (оранжевый — обычный таймер, красный — фокус, зелёный — отдых).
- Настройки → Система: добавлен переключатель «Время на свёрнутом острове» (`collapsed_time`), позволяющий скрыть часы в чёлке, оставив боковые значки.
- Навигация: в раскрытом острове стрелки `←` / `→` переключают вкладки по кругу (вне заполненных текстовых полей) и возвращают из настроек или центра уведомлений на текущую вкладку.
- Внешний вид и виджеты: скорректированы размеры шрифта времени на свёрнутом острове и текста сообщений уведомлений; в виджете батареи убран отдельный значок молнии.

### EN

- Today tab → Timer: added Pomodoro mode ("Standard timer" / "Pomodoro") with configurable focus (1–120 min) and break (1–60 min) durations, cycle count (1–12), automatic phase transitions, phase skip, progress bar, and color-coded collapsed indicator (orange for standard timer, red for focus, green for break).
- Settings → System: added the "Time on collapsed island" (`collapsed_time`) toggle to hide the center clock while keeping side icons.
- Navigation: in the expanded island, `←` / `→` arrow keys cycle through tabs (when not editing a non-empty text field) and return from Settings or Notification Center to the current tab.
- UI & widgets: adjusted font sizes for the collapsed clock and notification messages; removed the separate lightning bolt icon from the battery widget.

## [1.7.1] — 2026-11-16

### RU

- Плеер: исправлено зависание кнопок управления и перемотки при воспроизведении из браузера (Chrome / YouTube и другие SMTC-источники) — устаревшие и пересозданные сессии автоматически обновляются, закрытые отсеиваются, а при сбое переподключается `GlobalSystemMediaTransportControlsSessionManager`.
- Плеер: добавлены таймауты ожидания WinRT/SMTC-операций, пауза перед повтором загрузки сбойной обложки, флаг `KEYEVENTF_EXTENDEDKEY` для аппаратных медиаклавиш (`SendInput`), точный статус выполнения перемотки и отказ от лишнего фонового обновления радио и яркости при нажатии кнопок плеера.
- Ввод и перемотка: при внешнем перехвате захвата мыши (`WM_CAPTURECHANGED`) сбрасывается зависшее состояние нажатия, а перемотка завершает отправку финальной позиции, даже если кнопку мыши отпустили за пределами полосы прогресса.

### EN

- Media player: fixed unresponsive transport buttons and seek bar during browser playback (Chrome / YouTube and other SMTC sources) by recovering stale or recreated sessions, filtering out closed sessions, and resetting `GlobalSystemMediaTransportControlsSessionManager` on failures.
- Media player: added WinRT/SMTC wait timeouts, retry cooldown for failed album art fetches, `KEYEVENTF_EXTENDEDKEY` in `SendInput` media key fallback, accurate seek command outcome tracking, and skipped unrelated radio and brightness refreshes on media commands.
- Input & seeking: reset stuck pressed state on external capture loss (`WM_CAPTURECHANGED`) and ensured final seek position is dispatched even when dragging and releasing outside the seek bar.

## [1.7.0] — 2026-11-16

### RU

- Возвращён мини-плеер на свёрнутом острове (обложка, название, исполнитель, прогресс трека и линия таймера, с периодическим и мгновенным при смене раскладки показом времени и значков); вместо полосатого эквалайзера используются живые боковые аудиоволны (WASAPI), добавлен переключатель «Мини-плеер на свёрнутом острове» в Настройках → Система (`collapsed_player`).
- Вкладка «Управление»: добавлен виджет «Не беспокоить» для стилей Windows и macOS (в лотке редактирования сетки).
- Уведомления: нажатие на всплывающее уведомление открывает отправившее его приложение (фокусирует окно или поднимает из трея/запускает мессенджеры, соцсети, браузеры и UWP-приложения) и помечает уведомление прочитанным; правый клик по капсуле скрывает её.
- Уведомления: автоматическое скрытие системных баннеров Windows (`ShowBanner`) при включённых всплывающих уведомлениях (с резервным копированием и восстановлением), синхронизация прочтения с Центром уведомлений Windows, убрана лишняя кнопка «Очистить» (оставлена «Прочитать все»), форматирование заголовков мессенджеров, выровненный акцентный счётчик непрочитанных без подложки и поддержка цветных эмодзи.
- Настройки → Система: убрана подложка у чипов значков чёлки и добавлены разделители между параметрами.

### EN

- Restored the collapsed mini-player (album art, title, artist, track progress and timer line, with periodic and keyboard-layout-triggered face peek), using live WASAPI stereo edge waves instead of the old bar equalizer, and added a toggle in Settings → System (`collapsed_player`).
- Controls tab: added the "Do Not Disturb" widget for Windows and macOS styles (available in the edit-mode widget tray).
- Notifications: clicking a popup notification opens or focuses the sending application (bringing windows to the front or waking messengers, social apps, browsers, and UWP apps from tray) and marks it as read; right-clicking dismisses the capsule.
- Notifications: automatic suppression of native Windows banners (`ShowBanner`) while popup notifications are enabled (with backup and restore), read-state sync with Windows Notification Center, removed the redundant "Clear" button in favor of "Mark all read", messenger title formatting, baseline-aligned accent unread count without backdrop, and color emoji support.
- Settings → System: removed card backdrop on collapsed notch icon chips and added dividers between options.

## [1.6.1] — 2026-11-14

### RU

- Уведомления: нажатие «Очистить» (и закрытие отдельного уведомления по `×`) теперь фиксирует ключи как прочитанные, чтобы старые уведомления не возвращались при приходе новых; история прочитанных увеличена до 2000 записей.
- Уведомления: счётчик непрочитанных и буква-заглушка иконки приложения теперь используют контрастный цвет (`on_color`) вместо цвета фона, плашка «Не беспокоить» не наезжает на правые кнопки, а в списке «Приложения» появилась прокрутка.

### EN

- Notifications: clicking "Clear" (and dismissing individual items with `×`) now marks keys as read so cleared notifications do not reappear when new ones arrive; read history limit raised to 2000 entries.
- Notifications: unread badge count and fallback app letter icon now use contrasting foreground color (`on_color`), the "Do Not Disturb" pill no longer overlaps header chips, and the "Apps" rules list supports scrolling.

## [1.6.0] — 2026-11-14

### RU

- Добавлен центр уведомлений Windows (иконка колокольчика рядом с шестерёнкой): просмотр системных уведомлений и напоминаний календаря, отметка «Прочитано», очистка, правила для приложений по правому клику (обычные, беззвучные, отключены), общий дисковый кэш иконок и всплывающая капсула под чёлкой (`Всплывающие уведомления` в Настройках → Система).
- По левому и правому краям свёрнутой чёлки при воспроизведении музыки анимируются живые стерео-аудиоволны (WASAPI), а в стиле macOS активный таймер получил оранжевую окантовку.
- Левый и правый значки свёрнутого острова настраиваются в Настройках → Система (`layout`, `wifi` / режим полёта, `bluetooth` с индикацией подключения, `battery` или пусто).
- Вкладка «Сегодня»: добавлены уровни важности задач, скрываемое поле добавления, удаление слов по `Ctrl+Backspace` и удаление строки по `Fn+Backspace`; переработан UX/UI календаря и читаемость кнопок `+`.
- Вкладка «Управления»: обновлён дизайн и размеры (`1×1`, `1×2`) виджета батареи, цвета батареи в стиле macOS, ползунки в стиле Windows и исправлено определение состояния Wi-Fi и Bluetooth.
- Настройки вкладок: порядок вкладок теперь меняется перетаскиванием мышью вместо кнопок со стрелками.
- Стекло и контраст: исправлено размытие подложки в Windows 11, учёт прозрачности переднего плана и стекла в APCA, а бюджет памяти и документация приведены к фактическим замерам (до ~55 МБ в пике).

### EN

- Added a Windows Notification Center (bell icon next to Settings): system notifications and calendar reminders, mark-read and clear-all actions, per-app right-click rules (Normal, Silent, Disabled), shared disk icon caching, and a floating capsule popup (`Popup notifications` in Settings → System).
- Added live stereo audio waves along the left and right edges of the collapsed notch during playback (WASAPI) and an orange border for the active timer badge in macOS style.
- Left and right collapsed notch slots are now configurable in Settings → System (`layout`, `wifi` / airplane mode, `bluetooth` with connected-device state, `battery`, or `none`).
- Today tab: added task importance levels, an auto-hiding add-task field, `Ctrl+Backspace` word deletion and `Fn+Backspace` line deletion; redesigned calendar UX/UI and `+` button contrast.
- Controls tab: redesigned Battery widget (`1×1`, `1×2`), added macOS battery colours and Windows-style sliders, and fixed Wi-Fi and Bluetooth status detection.
- Tab settings: tab order is now changed by mouse drag-and-drop instead of arrow buttons.
- Glass and contrast: fixed Windows 11 backdrop blur, factored foreground and glass opacity into APCA contrast checks, and updated memory budgets and documentation to match measured usage (up to ~55 MB peak).

## [1.5.0] — 2026-11-13

### RU

- Виджеты получили новый вид по макетам: открытые дуги и графики-«искры» в статистике, мягкий цветной «ореол» в углу карточек, обновлённые «Батарея», «Погода», «Таймер», «Задачи» и «Эта неделя». День недели и события выделяются цветом темы.
- «Задачи»: новый размер 4×3.
- «Часы»: шесть циферблатов — «Часы», «Классика», «Точки», «Шкала», «Минимал» и «Небо» — заменили прежние пять, поэтому сохранённый циферблат может выглядеть иначе. Восход и закат для «Неба» считаются по координатам города из погоды.
- «Скорость сети»: размер 6×2 убран, 4×2 переработан со спидометром. «GPU» в размере 2×2 показывает «занято / всего» видеопамяти.
- «Батарея»: режим энергосбережения теперь отражается в карточке, а в размере 2×2 заливка показывает заряд.
- Режим стекла снова работает на Windows 10 и при программном откате размытия: исправлены стили окна-подложки, обработка стирания фона и восстановление формы/акцента при обновлении порядка окон.

### EN

- Widgets have a new look based on the design mockups: open arcs and sparklines in Stats, a soft coloured glow in the card corner, and refreshed Battery, Weather, Timer, Tasks and This week cards. The current day and events use the theme colour.
- Tasks: new 4×3 size.
- Clock: six faces — Clock, Classic, Dots, Ruler, Minimal and Sky — replace the previous five, so a saved face may look different. Sunrise and sunset for Sky are calculated from the weather city's coordinates.
- Network speed: the 6×2 size is removed and 4×2 is redesigned with a speedometer. GPU at 2×2 shows used / total video memory.
- Battery: the energy saver state now shows on the card, and at 2×2 the fill shows the charge level.
- Glass mode now works reliably on Windows 10 and on backdrop fallback: fixed backdrop window styles (`WS_EX_NOREDIRECTIONBITMAP` / `WS_EX_LAYERED`), background erase handling, and region/accent recovery on Z-order changes.

## [1.4.0] — 2026-11-12

### RU

- Island теперь называется Kite Island и получил новый знак — воздушного змея. Обновлены иконка программы, логотип и значок в трее: он перерисовывается под размер значков Windows, контрастирует со светлой и тёмной панелью задач и сразу меняет цвет при смене темы. Папка установки и настройки остались прежними.
- События острова можно записывать в Google Календарь и iCloud: в форме события появился переключатель «Записать в …». Правка и удаление события, а также выключение переключателя обновляют и календарь. **Чтобы запись в Google заработала, переподключите аккаунт Google в настройках календаря: нужны новые права доступа.**
- Календари загружают события за текущий и следующий год (раньше — неделя назад и два месяца вперёд), с постраничной загрузкой, чтобы длинные списки не обрезались молча.
- Синхронизация календарей стала инкрементальной: Google отдаёт только изменения, iCloud не скачивает события заново, пока календарь не менялся. Раз в сутки выполняется полная перезагрузка.
- Карточка плеера возвращается к играющему источнику при смене вкладки и сворачивании острова, если её переключали стрелками.
- В журнал `island.log` пишутся сводки по календарям Google и медиасессиям, чтобы проще искать причины, почему события или плеер не видны.
- Яндекс Браузер показывается в плеере, если в его настройках включено «Показывать системный плеер при нажатии клавиш для управления медиа».

### EN

- Island is now called Kite Island and has a new kite logo. The app icon, logo and tray icon are updated: the tray icon is drawn at the Windows icon size, stays legible on light and dark taskbars and recolours right away when the theme changes. The install folder and settings are unchanged.
- Island events can be written to Google Calendar and iCloud: the event form has a new "Add to …" switch. Editing or deleting the event, or turning the switch off, updates the calendar too. **To make writing to Google work, reconnect your Google account in the calendar settings: new access permissions are required.**
- Calendars now load events for the current and next year (previously a week back and two months ahead), with paging so long lists are no longer cut off silently.
- Calendar sync is now incremental: Google returns only changes, and iCloud skips downloading while the calendar is unchanged. A full reload runs once a day.
- The player card returns to the source that is actually playing when you switch tabs or collapse the island, if it was switched with the arrows.
- `island.log` now records summaries for Google calendars and media sessions to make it easier to find out why events or the player are missing.
- Yandex Browser shows up in the player when "Show system player when media keys are pressed" is enabled in its settings.

## [1.3.1] — 2026-11-12

### RU

- Ползунки громкости и яркости плавно доходят до нуля, граница заливки всегда ровная, значок и проценты остаются читаемыми на любом уровне.
- Автоподбор контраста текста (APCA) всегда включён, переключатель убран из настроек.
- Пустая колонка справа больше не появляется, когда ряду вкладок не хватает нескольких пикселей.
- Google Календарь синхронизируется через Google Calendar API; поля Apple ID раскрываются кнопкой «Подключить», а таймер больше не пишет цифры в форму календарей.
- Перемотка видео в браузере больше не пропадает; при нескольких источниках звука стрелки в шапке плеера переключают карточку между ними.
- Последний замер скорости сети сохраняется до следующего замера, в том числе после перезапуска.
- На вкладке «Приложения» при алфавитном указателе нет второй полосы прокрутки.
- Список «Что нового» показывается на языке интерфейса.
- Виджет «Батарея» переехал во вкладку «Управление» (лоток виджетов), «Статистика» снова 10 колонок.
- Курсор в поле добавления задачи больше не уезжает вперёд по мере набора; убран лишний значок «+», кнопка со стрелкой и рамка поля окрашиваются системным акцентом.

### EN

- Volume and brightness sliders now go smoothly down to zero with a flat fill edge, and the icon and percentage stay readable at any level.
- Automatic text contrast (APCA) is always on; its switch was removed from Settings.
- No more empty column on the right when the tab row is a few pixels short.
- Google Calendar syncs through the Google Calendar API; Apple ID fields open with the Connect button, and the timer no longer types digits into the calendar form.
- Seeking browser video no longer disappears; with several audio sources, arrows in the player header switch the card between them.
- The last network speed test result is kept until the next test, including across restarts.
- The Apps tab no longer shows a second scrollbar next to the alphabet index.
- The "What's new" list follows the interface language.
- The Battery widget moved to the Controls tab (widget tray); Stats is back to 10 columns.
- The caret in the add-task field no longer drifts ahead as you type; the redundant "+" icon is gone, and the arrow button and field border follow the system accent.

## [1.3.0] — 2026-11-11

### RU

- Подключение Google Календаря (OAuth 2.0 PKCE) и Apple iCloud Календаря (CalDAV) напрямую без ручного экспорта `.ics`.
- Раздел «Что нового» во вкладке «Обновления» с автоматическим показом изменений после обновления.
- Мгновенный отклик на смену системной раскладки клавиатуры (RU/EN) и индикатор заряда батареи ноутбука в капсуле.
- Автоматический подбор контраста текста по алгоритму APCA при выборе пользовательских цветов оформления.
- Улучшенное размытие фона (Acrylic HostBackdrop) и плавная анимация сворачивания и разворачивания острова.
- Оптимизация потребления памяти, исправление обрезки текста при масштабировании DPI и защита от случайного перетаскивания.

### EN

- Connect Google Calendar (OAuth 2.0 PKCE) and Apple iCloud Calendar (CalDAV) directly, without exporting `.ics` by hand.
- "What's new" section on the Updates tab, shown automatically after an update.
- Instant response to system keyboard layout changes (RU/EN) and a laptop battery indicator in the pill.
- Automatic text contrast (APCA) when choosing custom theme colors.
- Better background blur (Acrylic HostBackdrop) and smooth island collapse and expand animation.
- Lower memory use, fixed text clipping under DPI scaling and protection against accidental dragging.

## [1.2.0] — 2026-11-01

### Добавлено

- Peek лица во время мини-плеера: на свёрнутом острове, пока играет музыка, лицо периодически проявляется на несколько секунд и возвращается к мини-плееру. Показ также запускается сразу при смене раскладки, времени или Wi-Fi.

### Изменено

- Peek лица: переход проявления и возврата стал медленнее, а периодический показ идёт раз в 20 секунд.
- Масштаб интерфейса: возвращена прежняя логика до 0.5.2 — множитель к DPI монитора (ключ `ui_scale`, 0.9–2.0), а не абстрактная шкала 50–150 без привязки к DPI.
- Вид и Today: правки оформления вкладки Today, таймера, обоев и цветов интерфейса.

## [1.0.0] — 2026-10-25

### Добавлено

- Собственные вкладки (#21): в Настройках → Вкладки можно создать вкладку с любым названием, переименовать и удалить (корзина просит подтверждения). В режиме правки на неё ставятся любые виджеты из каталога других вкладок, сетка 10×5. Включённых вкладок не больше 8, лишние создаются выключенными. Хранятся в `config.toml` (`custom_tabs`, строка «номер|название|раскладка»).
- Управление: виджеты «Режим полёта» и «Энергосбережение» (в лотке, ставятся в режиме правки). Значки самолёта и батареи нарисованы векторно в стиле остальных.
- Название плитки, которое не помещается, один раз прокручивается при открытии острова и смене вкладки, потом стоит на месте с многоточием.

- Apps: кастомизация вкладки (#14). Кнопка-значок справа под поиском переключает вид: список или сетка (значок показывает текущий вид; в сетке плитки с иконкой и названием, стрелки вверх/вниз двигают выбор на ряд). Если есть избранные, по умолчанию показаны только они, справа ссылка «Все приложения ›»; в полном списке слева «‹ Избранные». Без избранных сразу виден полный список (первая поставленная звезда его не прячет). Полный список: сверху недавние, ниже все приложения по алфавиту с буквенными заголовками. Справа алфавитная полоса: нажатие на букву или протяжка вверх-вниз прокручивает к ней, буквы рядом с текущей увеличиваются и сдвигаются влево-вверх. Иконки приложений теперь 48 px и уменьшаются усреднением, а не выборкой пикселей, поэтому стали заметно чётче. Вид и режим сохраняются в `state.txt` (`apps_grid`, `apps_all`); у каждой комбинации режима и вида своя позиция прокрутки. Поиск всегда идёт по всем приложениям.
- Буфер: раздел «Быстрый доступ» (#13). Вкладка Clipboard делится на два раздела с переключателем вверху: «Быстрый доступ» — постоянное хранилище (до 30 записей) файлов любого формата, ссылок, текстов и картинок, и «Буфер» — история скопированного, как раньше. В хранилище файлы записываются только путём (всегда актуальная версия, место не тратится), ссылки и текст — содержимым, картинки из буфера — копией PNG в `%APPDATA%\island\quick`. Список записан в `quick.txt`, зашифрованном DPAPI, как история. Если файла нет на месте (удалён, перемещён, диск недоступен), запись помечается «не найден», а в превью предлагается «Убрать из списка»; наличие файлов проверяется в фоновом потоке, поэтому недоступный сетевой диск не подвешивает остров. Запись открывается по Enter (файлы и ссылки) или вставляется в прежнее окно (текст и картинки), копируется по `Ctrl+C`, убирается по `Del`; к фильтрам Все / Текст / Ссылки / Фото добавлен «Файлы».
- Перетаскивание на остров: когда на остров наводят файл, ссылку или текст, свёрнутый остров (и режим «полоска») превращается в плашку «Быстрый доступ — Отпустите, чтобы добавить», а у раскрытого такая же надпись закрывает содержимое. После броска надпись на секунду показывает итог: «Добавлено: N», «Уже в быстром доступе» или «Быстрый доступ заполнен» (лимит 30, закреплённое не вытесняется; система показывает «нельзя»). Приём работает через OLE (`IDropTarget`), для него главный поток острова теперь STA.
- Перетаскивание из «Быстрого доступа» наружу: строку можно потянуть в проводник, мессенджер или редактор. Файл отдаётся файлом, ссылка — ссылкой и текстом, текст — текстом, картинка — файлом PNG и битмапом. Разрешены только копирование и ссылка, перенос не предлагается, чтобы получатель не забрал исходный файл. Расшифрованная копия картинки лежит во `%TEMP%\island-drag` и удаляется при следующем перетаскивании через час.
- Горячая клавиша раздела: кнопка «Назначить горячую клавишу» вверху справа в «Быстром доступе» ждёт сочетание (нужен хотя бы один модификатор, Esc — отмена, × — снять). Сочетание сохраняется в `config.toml` (`quick_hotkey`), открывает остров сразу на «Быстром доступе» с фокусом в поиске. Занятое другой программой или Apps сочетание не принимается, о причине сказано в нижней строке.

### Изменено

- Управление: значки всех плиток подогнаны под размер значка Wi-Fi и стоят на одном расстоянии от левого края; у плитки Wi-Fi, как у Bluetooth и «Аудио», перед стрелкой тонкая черта. Полосы ползунков громкости и яркости тоньше на 20% (зона нажатия прежняя).
- Статистика: карточки «Диск», «Сеть», «В работе» и «Скорость сети» стали насыщеннее: крупные числа, полоса заполнения диска со свободным местом и процентом, два блока скоростей, время работы по старшей единице, строка и кнопка замера внизу.
- Буфер: записи истории живут сутки и удаляются сами (при запуске, при показе вкладки, по новой записи и раз в час вместе с файлами картинок). Закрепление теперь переносит запись в «Быстрый доступ» и убирает её из истории, а прежние закреплённые записи при первом запуске переезжают туда же (что не влезло в 30, остаётся обычной записью). Заголовок «ЗАКРЕПЛЕНО» в истории убран, высота вкладки 328 px.
- Буфер: путь `file:///C:/x` теперь читается как `C:/x` (раньше оставался `/C:/x`, и файл считался недоступным).

- Виджеты: сетка вкладок Управление, Сегодня и Статистика занимает всю ширину острова (до 12 колонок), а не только исходные 6–10, поэтому место по бокам тоже доступно для размещения. Синие ручки растягивания окна показываются, только если остров ещё можно растянуть (не больше 10 колонок и 4 рядов).
- Настройки → Система: «Прятать остров при скриншоте» (ключ `hide_on_screenshot`, по умолчанию включена, как раньше). Если выключить, по PrtSc и Win+Shift+S остров остаётся на экране и попадает в кадр.
- Управление: у ползунков громкости и яркости произвольная длина — толщина всегда одна ячейка, длина любая от 2 ячеек, а лимит — только доступная сетка (что не помещается в окно, не ставится). Ручек две: угловая (правый нижний угол) тянет длину лёжа, вторая (правый верхний угол, двойная вертикальная стрелка) — длину стоя, вверх от нижнего края. Ориентация меняется только по явному жесту: ручку нужно протянуть не меньше чем на ячейку, иначе размер остаётся прежним; щелчок по верхней ручке просто ставит ползунок или кладёт его. Плеер: высота 2 ячейки (или полоса в 1 ряд), ширина любая от 3 ячеек, лимит — доступная сетка, вид (узкий, полный, полоса) подбирается по форме. Плитки — до 4 ячеек. Щелчок по угловой ручке у виджетов с произвольной длиной перебирает только крупные шаги. Размер в `config.toml` записывается ячейками (`:6x1`), старые номера читаются как раньше.
- Виджеты: сетка как в Пункте управления iOS (#19). Базовая ячейка 1×1 — 56 px (48 px с зазором 8), виджет занимает целое число ячеек стандартного размера (1×1, 2×1, 2×2, 4×1, 4×2, 4×4 и т. д.), позиции и перетаскивание — строго по ячейкам. Размеры всех виджетов Управления, Сегодня и Статистики пересмотрены, содержимое подогнано (недельная карточка теперь 3 размера, а не 4). Раскладка в `config.toml` помечается `v2`; старые строки читаются и приводятся к ближайшим стандартным размерам без потери виджетов.
- Виджеты: автоуплотнение (#20). Пока вкладку правят, виджеты стоят где поставлены, пустоты допустимы и ничего не «убегает». По «Готово» (и при загрузке раскладки) виджеты сдвигаются в свободные ячейки, но только если это освобождает целый ряд или столбец и остров становится меньше; одна пустая ячейка внутри раскладки — не повод переставлять. Высота острова подстраивается под содержимое. В Настройках → Система опция «Свободная раскладка виджетов» (ключ `free_layout`, по умолчанию выключена) отключает уплотнение совсем; в режиме правки пустые ячейки подсвечиваются.
- Буфер обмена: в превью между содержимым записи (текст, ссылка, файл, изображение) и метаданными проведена тонкая разделяющая линия.
- Буфер обмена: служебная информация (тип, время, размер) визуально отделена от содержимого записей. В превью метаданные вынесены в отдельный нижний блок мелким приглушённым шрифтом с запасом под разделитель, а длинный текст и пути аккуратно переносятся и обрезаются без наезда на подвал. В списке и превью для файлов, ссылок и изображений используется единый формат с отделением имени/адреса от размера и времени.
- Настройки: подпись «Акцентная капля» (Accent Pill) стоит вплотную к переключателю, группа прижата к правому краю, в обоих языках.
- Пилюльки (чипы): ширина рассчитывается динамически по измеренной ширине текста под текущий язык интерфейса со стандартным отступом (вместо жёстко заданной ширины или приблизительного подсчёта по числу символов). Текст на русском и английском («Акцент» / «Accent», «Фон» / «Background», фильтры буфера обмена, разделы обоев) больше не упирается в края, а при нехватке места ряд аккуратно переносится на следующую строку.
- Календарь: у ближайшего события и в списках дня показывается время окончания («10:00–11:30»). Если событие кончается в другой день, подпись такая: «22:00 → 16 окт 01:30», для событий на несколько дней — «весь день → 18 окт». Окончание берётся из `DTEND` и `DURATION` (раньше читался только `DTEND`). У событий без окончания показывается только начало.
- Календарь: ближайшее событие ищется только на 30 дней вперёд, более далёкие не показываются.
- Настройки → Поведение: «Свёрнутый остров» — «Авто» (как раньше: чёлка с плеером и временем, полоска над окнами на весь экран) или «Всегда полоска» (ключ `collapsed_mode = "auto" | "strip"`, по умолчанию «Авто»). В режиме «Всегда полоска» мини-плеер, время и уведомления на свёрнутом острове не показываются, остров раскрывается при наведении на верхний край.
- Задачи: чип «Убрать выполненные» в шапке карточки удаляет выполненные дела насовсем (невыполненные не трогает). В Настройках → Поведение новая опция «Убирать выполненные задачи в новый день» (ключ `todo_clean_done`, по умолчанию выключена): после полуночи, а при закрытом острове — при первом показе списка, выполненные убираются сами. День последней проверки хранится в `todo.txt` (`#day=`).
- Задачи: в шапке карточки чип сортировки (по нажатию «Вручную» → «По дате» → «По статусу»). «По дате» ставит новые задачи сверху, а задачи без даты (созданные в старых версиях) в конец; «По статусу» поднимает невыполненные. Выбор хранится в `todo.txt`, время создания записывается при добавлении задачи, старые файлы читаются как раньше. Отметка и добавление переставляют строки плавно.
- Настройки стекла: ползунок «Прозрачность» показывается только в стиле «Windows», выбор «Материал» — только в «macOS», так что двух контролов с одинаковым эффектом больше нет. Значения обоих ключей по-прежнему хранятся в конфиге; в стиле Windows материал фиксирован («Regular»), в macOS плотность задаёт только материал.
- Панель вкладок: подпись выбранной вкладки читается на любой подложке (на акцентной капле — белая или чёрная по контрасту, на нейтральной — основной цвет текста), подписи невыбранных приглушены до 68 %, тень капли стала мягче. Акцентная капля теперь почти непрозрачная.
- «Стиль цветов»: вариант «iOS» переименован в «macOS». В конфиге пишется `palette_style = "macos"`, прежнее значение `ios` по-прежнему читается.

### Исправлено

- Удаление собственной вкладки в настройках роняло остров (в релизной сборке — `0xC0000409`): порядок вкладок обновлялся позже, чем пересчитывались ширины подписей, и ряд обращался к удалённой вкладке.

## [0.7.0] — 2026-10-22

### Добавлено

- Часы: пять новых циферблатов вместо прежних, у каждого своя композиция под каждый размер карточки (120×88, высокая 120×152 и новая широкая 248×88): «Классика» (день недели, дата и крупное время), «Стрелки» (аналоговый циферблат с секундной стрелкой), «Кольцо секунд», «StandBy» (часы и минуты разными цветами) и «Перекидные» (цифры на плитках со сгибом). Выбранный стиль в режиме выбора (двойной клик) показывают точки внизу карточки. Номер стиля `clock_style` теперь указывает на новые циферблаты.
- Сборка с функцией `gallery` (`cargo run --features gallery -- --gallery <папка>`) рисует все виджеты во всех размерах в PNG, в светлой и тёмной теме, для проверки дизайна. В обычную сборку не входит.

### Изменено

- Погода: у каждого размера своя раскладка — компактная (температура, состояние, значок), обычная в духе виджета Погоды iOS (город, крупная температура, состояние) и широкая (значок и температура слева, состояние и город справа).
- Stats: у карточек единая шапка — значок цвета метрики и подпись прописными. Диск показывает полосу заполнения, а в широком размере свободное место; «Сеть» — загрузку и отдачу цветными стрелками, в широком размере двумя колонками; «Аптайм» — время включения, в широком размере число процессов. «Топ приложений» переключается сегментом RAM | CPU. «Скорость сети»: в узком размере загрузка крупно, отдача строкой под ней и круглая кнопка запуска, в широких — обе скорости рядом и кнопка-капсула. Мини-кольцо показывает подробность (частоту, видеопамять, занятую память).
- Таймер: низкая полоса получила кольцо, крупный остаток с «из 05:00» и круглые кнопки пуска и сброса; колокольчик в полной карточке перенесён под кольцо.
- Неделя: ряды дней распределены по высоте карточки, сегодняшний день отмечен красным кругом, выходные приглушены, стрелка месяца стоит сразу за заголовком.
- Задачи: в низкой карточке плотнее шапка и поле ввода, список показывает целое число строк.
- Значки нарисованы заново в духе SF Symbols: векторные, со скруглёнными концами и единой толщиной линии, вместо тонких глифов Segoe Fluent Icons. В Пункте управления, плеере и «Питании» значки залитые, в инструментах (поиск, правка, закрытие) — линейные. Значки чуть крупнее прежних и не теряются рядом с текстом.
- Типографика на вариативном Segoe UI Variable: у каждой роли свой точный вес (основной текст 540, заголовки и кнопки 600, вторичный текст 430, заголовки секций 660, числа 690, часы 620) и оптический размер по кеглю, как у SF Pro Text/Display. Раньше почти весь текст был одинаково полужирным. Меняющиеся числа (проценты, время, таймер, часы, скорость) набираются табличными цифрами и не дрожат; заголовки секций прописными получили разрядку. Время в кольце таймера и значения в карточках диска, сети и аптайма стали крупнее.
- У каждой функции свой цвет, как в iOS (стиль цветов iOS). Wi-Fi и Bluetooth синие, «Аудио» розовое, ночной свет оранжевый, тёмная тема индиго. Во включённом состоянии цветом заливается бейдж плитки, а сама плитка остаётся стеклом с лёгким оттенком, поэтому текст читается на любом цвете. Ползунки громкости и яркости, кнопка воспроизведения и перемотка белые, как в Пункте управления. Кнопки «Питания» различаются цветом значка (от синего к красному). Сегодняшний день в календаре красный, задачи синие, удаление задачи при наведении красное, звезда избранного и солнце в погоде жёлтые, колокольчик таймера оранжевый, CPU синий. Полосы «Топ приложений» окрашены цветом выбранной метрики. Строки списков устройств, буфера обмена и быстрых ссылок получили цветные плашки по типу записи; подключённое устройство — зелёная плашка с галочкой.
- Вторичный текст в стиле iOS приглушён до уровня Secondary Label, а подписи справа в строках списков и заголовки секций стали вторичным цветом: иерархия читается с первого взгляда.
- Перетаскивание виджетов в режиме правки как в Пункте управления iOS: пока виджет в руке, соседи плавно расступаются, а на целевом месте видна тень нужного размера. Отпускание фиксирует ровно то, что видно. Виджет всегда куда-то встаёт: если под курсором тесно, он меняется местами с соседом, сдвигает соседей (вниз, вправо, вверх или влево, каскадом) или встаёт в ближайшее свободное место. Курсор ушёл дальше, и вытесненные соседи возвращаются на свои места. Раскладка перестраивается после короткой задержки (90 мс) или сразу при рывке, поэтому не мигает при случайных движениях.
- Смена размера угловой ручкой и кнопкой размера тоже расталкивает соседей, а у края окна сдвигает сам виджет. Раньше размер просто не менялся, если рядом было занято. Если размер под курсором не помещается даже так, сразу видна надпись «Не хватает места».
- Тень-приёмник заметнее (заливка и обводка акцентом), поднятый виджет слегка прозрачный, чтобы тень была видна сквозь него. Надпись «Не хватает места» появляется сразу, пока виджет в руке, а не после отпускания.

### Исправлено

- Скорость сети в узком размере: текст больше не налезает на кнопку и на соседние подписи.
- Таймер: колокольчик больше не перекрывает кольцо в низкой карточке.
- Задачи: из-под списка в низкой карточке больше не торчит срезанный край следующей задачи.
- Плитки Controls: в узком размере разделитель перед стрелкой не зажимается между значком и стрелкой.
- Цвет надписи на акцентной заливке выбирается по контрасту WCAG: на светлых акцентах (бирюзовый, мятный, жёлтый) текст стал тёмным и читается, раньше он оставался белым с контрастом около 2,5:1.
- Закрытие правки во время смены размера ручкой больше не оставляет несохранённый промежуточный размер: раскладка возвращается к той, что была до жеста.
- Правка `config.toml` снаружи во время перетаскивания применяется после отпускания и не сбивает жест.

## [0.6.0] — 2026-10-20

### Добавлено

- Перемотка трека прямо с острова: клик и перетаскивание по полосе прогресса, колесо мыши над ней и кнопки «−10 с» / «+10 с» в ряду управления плеером (если плеер не поддерживает перемотку, элементы скрыты).
- Календарь работает с несколькими iCal-ссылками сразу (до 8): события объединяются и дедуплицируются, недоступная ссылка не ломает остальные. `calendar_ics` принимает одну ссылку или список; в форме ссылки показываются в сокращённом виде, их можно добавлять и удалять.
- Расширенная карточка недели (размер 4) со списком событий на сегодня: прошедшие приглушены, текущее подсвечено, «+N ещё»; если места не хватает, карточка показывает одно событие.
- Сохранение состояния между запусками (`state.txt`): таймер (с учётом выключения компьютера), последняя открытая вкладка, кэш погоды, зашифрованный кэш календаря по каждой ссылке, пауза записи буфера, сортировка в Stats и раздел «Обоев».
- Квадратная сетка виджетов (шаг 16 px): в режиме правки видны вершины сетки (точки, «+» на углах), позиция и размер виджетов привязаны к ячейкам, место, куда встанет виджет, подсвечивается.
- Автоподгонка размера острова под видимые виджеты: вне режима правки остров вычисляет ограничивающий прямоугольник («окно») видимых виджетов и плотно обжимает свободное пространство, сохраняя минимальную ширину ряда вкладок и минимальную высоту содержимого (`min_cols`/`min_rows`).
- Ручки расширения сетки в режиме правки: с каждой стороны окна, имеющей запас до максимальной сетки, отображается подсвеченная полоса акцентного цвета с пульсирующей прозрачностью и стрелкой-шевроном наружу. Перетаскивание ручки наружу растягивает окно на целое число ячеек (остров следует за курсором с пружинной анимацией), одиночный клик расширяет сторону на +4 ячейки (до максимума). По нажатию «Готово» остров плавно сжимается пружиной до плотного размера.
- Переключатель «Акцентная капля» в Настройках и ключ `accent_pill` (0 — нейтральная плашка, 1 — заливка цветом акцента).
- Геометрическая маска тела острова при включённом стекле для любых радиусов `r > 0`.
- Страница настроек разбита на разделы «Внешний вид», «Вкладки», «Система»; выбранный раздел запоминается до выхода из программы.

### Изменено

- Модель сетки виджетов переведена на ячейки `CELL = 16 px` с зазором `GAP = 8 px` (размер виджета `(16w - 8) × (16h - 8)` px) с явными координатами `(col, row)` без гравитационной упаковки. Размеры виджетов подобраны так, чтобы сохранить прежние пиксельные габариты и исключить обрезание содержимого: плитки Controls `tile_wide` получили высоту 3 ячейки (40 px вместо прежних урезанных 26 px), слайдеры — 2 ячейки (24 px), плеер — 6 ячеек (88 px).
- Размеры островов вкладок с сеткой (`island_size`) теперь рассчитываются динамически непосредственно из параметров сетки (`cols * CELL - GAP + 2 * PAD` и `TOP + rows * CELL - GAP + PAD`), ползунок яркости в Controls стал полноправным виджетом сетки (без специального смещения `+34 px`), а устаревшая константа `TAB_SIZES` для вкладок с сеткой удалена.
- Формат параметров раскладки `layout_controls`, `layout_today`, `layout_stats` в `config.toml` обновлён до `[-]ключ[:размер]@col,row`. Устаревший формат (без запятой в координатах `@col`) автоматически обнаруживается и сбрасывается к стандартной раскладке по умолчанию без сбоев.
- Матовое стекло как в iOS 26 («Regular», тёмный: размытие фона + чёрная подкладка 41%): под телом острова снова размытый фон. Подложка теперь строится по самому контуру тела — плоский верх, «ушки», скруглённые углы — со сдвигом внутрь на 1 px, а не прямоугольником.
- Прозрачность стекла ограничена: 0% на ползунке «Прозрачность» даёт подкладку 41% (а не «дыру»), 100% — сплошное тело, ползунок работает по всей длине. Если в Windows выключены «Эффекты прозрачности» (размытия нет), предел плотнее — 60%.
- Подписи прямо на теле острова, без карточки под ними (невыбранные вкладки, заголовки секций и пустые списки в «Буфере» и «Приложениях», подвал «Буфера», счётчик и сообщения «Обоев», подсказка правки виджетов, правые подписи строк списков), — белые вместо серых (на светлом острове — чёрные): серые терялись на полупрозрачном теле.
- Подпись «Прозрачность недоступна» убрана: ползунок работает при любом включённом стекле.

### Исправлено

- Остров больше не уходит на задний план при развороте окна обычного приложения: скрывается он только за настоящей полноэкранной игрой (браузеры в F11, плееры и презентации его не прячут), положение «поверх всех окон» переутверждается.
- Цвета острова обновляются сразу при смене обоев и светлой/тёмной темы (в том числе у Wallpaper Engine), без сворачивания и разворачивания.
- Кнопка с карандашом перенесена вправо, к шестерёнке.

### Удалено

- Аддитивные карточки (`glass_add`) и значок «!» с плашкой о выключенных эффектах Windows (ключ `glass_hint_dismissed` пропускается): карточки рисуются обычной заливкой.

### Документация

- ТЗ `docs/GLASS_REDESIGN.md` приведено в соответствие с фактической реализацией (Редакция 6: без подложки размытия, предел прозрачности, разделы настроек).
- В `README.md` добавлен раздел об эффекте стекла и параметрах конфигурации.

## [0.5.2] — 2026-10-20
### Изменено

- Масштаб интерфейса: новая шкала 50–150% вместо множителя к DPI; 50 = прежние 130%, 100 (по умолчанию) = 170%, 150 = 210% суммарного масштаба, шаг 5. Ключ `ui_scale` заменён на `ui_scale_percent`; старое значение не переносится (масштаб сбросится на 100).
- Читаемость на стекле: серый (второстепенный) текст стал светлее, а при прозрачности 0 тело острова остаётся непрозрачным минимум на 20% (шкала 0–100% сохранена).

## [0.5.1] — 2026-10-20
### Добавлено

- Настоящее стекло: под раскрытым островом размытый фон окна прорисовывается сквозь тело. Прозрачность задаётся ползунком «Прозрачность» в Настройках (`glass_opacity`, 0–100, по умолчанию 70). Блик по кромке, осветление и подвижная «капля» сохранены; остров по-прежнему виден при записи экрана. Без системных «Эффектов прозрачности», при `glass = 0`, у свёрнутого острова и «полоски» тело сплошное.

### Изменено

- Настройка «Капля вкладки цветом акцента» (`accent_pill`) убрана; капля всегда нейтральная. Старый ключ в `config.toml` игнорируется.
- «Радиус углов» перенесён в левый блок страницы настроек.

### Исправлено

- Сброс настроек после перезагрузки: конфиг читается с повторами (при автозапуске файл может быть занят), понимает UTF-16, нечитаемый файл больше не затирается значениями по умолчанию; при первом чтении делается копия `config.toml.bak`, недостающие ключи дописываются в файл, запись идёт атомарно с запасной прямой записью, а отложенное сохранение сбрасывается при выходе.

## [0.5.0] — 2026-10-19
### Добавлено

- Тёмное стекло у раскрытого острова (без захвата экрана и размытия, остров остаётся виден при записи экрана): сплошное тело, мягкое осветление сверху и тонкий блик по кромке. Включается переключателем «Стекло» (`glass = 1` по умолчанию); при `glass = 0` вид прежний. Свёрнутый остров и «полоска» остаются сплошными.
- Выбранная вкладка подсвечивается одной подвижной «каплей» на пружинах: нейтральной или, при `accent_pill = 1`, акцентной; подпись выбранной вкладки окрашена в акцент.
- Карточки получили тонкие границы, переключатели и ползунки — блик; радиусы вложенных элементов вычисляются от внешнего.
- Настройка вкладок «Управление», «Сегодня» и «Статистика» (как на iOS): карандаш слева в ряду вкладок (или долгое нажатие на свободном месте) включает режим правки. Виджеты покачиваются; их можно перетаскивать (соседние плавно переезжают на свободные места), скрывать значком «−» и менять размер значком в правом нижнем углу карточки: нажатие переключает размер по кругу, а если потянуть за значок, карточка примагничивается к ближайшему допустимому размеру, пока остальные плавно перетекают. Скрытые виджеты лежат в лотке под вкладкой — нажатие возвращает виджет; если скрыто всё, показывается заглушка, а «Сбросить» возвращает раскладку по умолчанию.
- Сетка ячеек у каждой вкладки своя (Управление — 6 столбцов, Сегодня и Статистика — 10): встроенные виджеты имеют разную ширину, и на 4 столбцах нельзя точно передать их размеры. Виджеты ложатся на целые ячейки; если при смене размера или возврате виджет не помещается, он остаётся на месте («Не хватает места»).
- Виджеты подстраиваются под размер: у каждого есть 2–4 вида (компактный, обычный, широкий), шрифты не уменьшаются ниже читаемого. Плитки Wi-Fi/Bluetooth/Аудио/Ночной свет/Тёмная тема в узком размере показывают только значок.
- Раскладка хранится в `config.toml` (`layout_controls`, `layout_today`, `layout_stats`); неизвестные и повреждённые записи игнорируются, не влезающая раскладка заменяется стандартной.

### Изменено

- Месячный календарь на вкладке «Сегодня» раскрывается поверх виджета «Эта неделя» (закрывая то, что под ним) и затеняет остальные виджеты.
- Стандартная раскладка вкладок чуть пересчитана под сетку: размеры карточек отличаются от прежних на несколько пикселей.

## [0.4.4] — 2026-10-19
### Исправлено

- Приложения: звезда справа от приложения теперь добавляет его в «Избранное» и убирает оттуда (раньше клик перехватывала строка и запускала приложение).
- Полосу прокрутки можно перетаскивать мышью; клик по полосе переносит бегунок под курсор.

### Изменено

- Плеер: кнопка play/pause окрашивается в акцентный цвет темы.

## [0.4.3] — 2026-10-19
### Добавлено

- Часы: пять циферблатов — столбик, столбик с секундами, строка «ЧЧ:ММ», строка с полоской секунд и круглый (секунды — круговой индикатор, полный оборот — +1 минута). Двойной клик по часам включает режим выбора (подсветка и стрелки по бокам; выключается кликом мимо или через 5 секунд бездействия), стрелки и колесо мыши листают по кругу, выбор сохраняется (`clock_style` в `config.toml`).
- Таймер: поля «ч», «м», «с» — поля ввода своего времени (включая секунды); Enter или уход из поля применяет, колесо мыши меняет значение.
- Таймер: по окончании звучит стандартный сигнал будильника Windows через звуковое устройство по умолчанию (раньше зависел от звуковой схемы и мог молчать). В полях только цифры.
- NOTICE.md: сведения о происхождении проекта (вдохновлён Hitodama, код написан с нуля) и некоммерческом статусе.

### Исправлено

- Календарь: события обновляются каждые 5 минут (было 15) и при каждом открытии вкладки Today, если данные старше минуты.
- Календарь: при наведении на блок события снова виден значок редактирования ссылки (конфликт идентификаторов с полями таймера); убрана подпись про `config.toml`.
- Аудио: наушники и гарнитуры больше не называются «Динамики» — тип устройства читается из Windows.

### Изменено

- Часы: убраны три черточки между часами и минутами.

## [0.4.2] — 2026-10-18

### Исправлено

- Обновление: если остров установлен «для себя» в защищённую папку (например, `Program Files`), установщик не мог заменить старые файлы («отказано в доступе»). Теперь программа в таком случае запускает установщик с запросом прав администратора, а установщик, запущенный с правами администратора, выдаёт текущему пользователю право изменять папку установки — дальнейшие обновления и удаление работают без прав администратора.

## [0.4.1] — 2026-10-18

### Исправлено

- Wallpaper: остров падал при переходе из раздела «WE» обратно в «Папку», если в папке меньше картинок, чем обоев Wallpaper Engine.

## [0.4.0] — 2026-10-18

### Добавлено

- Обновления: кнопка «Проверить» в Настройках сверяется с последним релизом на GitHub; если версия новее, предлагает «Установить» — остров сам скачивает установщик, сверяет SHA-256 с `SHA256SUMS.txt` из релиза, тихо ставит обновление и запускается снова. Сама программа проверяет обновления не чаще раза в сутки; найденное обновление отмечается точкой на шестерёнке.
- Настройки: переключатель «Автообновление» (ключ `auto_update`, по умолчанию выключен) — суточная проверка сама скачивает и устанавливает найденную версию.

## [0.3.0] — 2026-10-18

### Добавлено

- Wallpaper: кнопка «Выбрать папку…» — системный диалог выбора папки с обоями; выбор сохраняется в `wallpaper_dir` в `config.toml`. Обои берутся из выбранной папки и её прямых подпапок (глубже не заходим), только `jpg`/`jpeg`/`png`/`bmp`; выбранная пустая папка больше не подменяется системными обоями.
- Wallpaper: раздел «WE» — обои Wallpaper Engine (подписки Steam Workshop и проекты программы; Steam и его библиотеки находятся автоматически). В карусели превью с названием, обои включает сам Wallpaper Engine (`-control openWallpaper`), поэтому анимация, плагины и настройки проекта работают; если Wallpaper Engine не запущен, остров его запускает. Обычная картинка из «Папки» снимает обои Wallpaper Engine. Раздел скрыт, если Wallpaper Engine не установлен.

### Изменено
- Wallpaper: размер миниатюр подбирается по масштабу экрана (центральная карточка больше не растягивается), кубическая фильтрация при отрисовке и увеличении; копии пикселей не держатся в памяти, лимит списка — 100 обоев.

## [0.2.2] — 2026-10-17

### Добавлено

- Полоска яркости экрана на вкладке «Управление» (панель ноутбука или внешний монитор по DDC/CI); скрыта, если устройство яркость не поддерживает.
- Настройки: «Масштаб интерфейса» (90–200 %, ключ `ui_scale`) — шрифты и панель растут вместе; применяется при отпускании ползунка, окно не выходит за границы монитора.
- Today: ссылка на календарь вводится прямо в острове (клик по «Календарь не подключён» или по карточке события; `https://`, `http://`, `webcal://`, пусто — отключить).
- Два языка интерфейса — русский и English (ключ `language`: `auto`/`ru`/`en`, переключатель в Настройках, по умолчанию — язык Windows); названия вкладок тоже переведены.
- Настройки: переключатель «Над окнами на весь экран — полоска» (ключ `strip_over_maximized`, по умолчанию вкл): остров не закрывает вкладки браузера; раскрывается при наведении на верхний край. Прежний выбор из `strip.txt` переносится автоматически.
- Анимации: плавное появление и сдвиг задач, отметка «выполнено», переход между неделей и месячным календарём.
- Apps: клавиша Delete скрывает выбранное приложение из списка (`apps_hidden.txt`).

### Изменено
- Интерфейс просторнее: больше отступы и панели; Today шире (больше места задачам), в Stats крупнее «Топ приложений» (иконки и текст), карусель Wallpaper крупнее.
- Масштаб в Настройках показывает итоговый процент с учётом масштаба Windows; по умолчанию — 150 % при 125 % в системе (шаг 5 %).

### Исправлено
- Буфер обмена: изображения (скриншоты и скопированные) снова сохраняются и показываются — шифрование PNG падало из-за открытого файла; повторное уведомление о том же снимке не создаёт дубль.
- Буфер обмена: при открытии выбирается первая запись, поэтому кнопки «Вставить / Копировать / Закрепить / Удалить» работают сразу.
- Настройки: убрано пустое место в обеих карточках.
- Wallpaper: превью чётче (384×216 вместо 160×90), боковые карточки обрезаются по краям, а не сжимаются по ширине.
- Today: длинные задачи переносятся (до 3 строк) вместо обрезки «…»; текст в поле ввода не заходит под кнопки.
- Apps: ярлыки `.lnk`/`.url` на удалённые программы и игры больше не показываются; неудачный запуск не попадает в «Недавние» и не увеличивает счётчик.

## [0.2.1] — 2026-10-17

### Добавлено
- Поддержка Windows 10 (2004+, сборка 19041): манифест (Per-Monitor V2, длинные пути, UTF-8), запасные шрифты (Segoe UI, Segoe MDL2 Assets), запасной рендер WARP без GPU, статичная CRT (не нужен VC++ Redistributable).
- Календарь: `COUNT` для еженедельных/ежемесячных/ежегодных повторов, переход на летнее время по дате события.
- История буфера обмена (текст и картинки) шифруется DPAPI: файлы читаются только вашей учётной записью Windows. Старые открытые файлы переводятся автоматически.
- `tools/package.ps1` и CI подписывают exe и установщик (Authenticode), если задан сертификат (`ISLAND_SIGN_PFX`/`ISLAND_SIGN_THUMBPRINT`, секреты `SIGN_PFX_BASE64`/`SIGN_PFX_PASSWORD`); без сертификата сборка не подписывается.

### Исправлено
- Ложные Ctrl+C/V/A при AltGr; потеря файлов истории при невалидном UTF-8; запись файлов теперь атомарна.
- Зависание командного потока из-за WinRT-вызовов (Wi-Fi, Bluetooth, медиа): ожидание ограничено 5 с.
- Отключение Wi-Fi больше не блокирует интерфейс; пути «Изображения», Windows и системный диск берутся из системы.
- Сборка: `--locked`, clippy в CI, проверка версии тега; установщик закрывает остров сначала мягко.

### Изменено
- `main.rs` разделён на модули (`wnd`, `window`, `events`, `input`, `render`), `Gfx` вынесен в `src/gfx.rs`; ширина подписей считается по раскладке DirectWrite, а не по числу символов.

## [0.2.0] — 2026-10-16

### Добавлено
- Today: месячный календарь. Раскрывается кнопкой рядом с «Эта неделя» или кликом по дню недели,
  дни с событиями помечены точками, клик по дню показывает его события.
- Today: редактирование задач (карандаш на строке, текст правится в поле внизу).
- Календарь: многодневные события, `EXDATE`, перенесённые вхождения повторов, отменённые события;
  «Ближайшее событие» обновляется раз в минуту, при ошибке загрузки показывается сообщение.

### Исправлено
- `calendar_ics` и `weather_city`, оказавшиеся под `[keys]`, молча игнорировались; теперь применяются, в лог пишется подсказка.
- Today: кнопки на строках задач и поверх поля ввода (удаление, «+») не срабатывали, потому что нажатие забирала нижняя область.

## [0.1.1] — 2026-10-16

### Изменено
- Stats: в «Топ приложений» вместо первых букв названий показываются иконки программ.

## [0.1.0] — 2026-10-16

Первый публичный выпуск.

### Добавлено
- Остров по центру верхнего края экрана: раскрывается при наведении, семь вкладок
  (Controls, Today, Stats, Clipboard, Apps, Wallpaper, Power).
- Свёрнутый вид: раскладка, время, Wi-Fi, мини-плеер, уведомления о громкости, таймере и зарядке.
- Настройки: цвета системы и своя палитра, радиус углов, порядок и состав вкладок, автозапуск.
- Глобальная горячая клавиша для вкладки Apps, `config.toml`.
- Установщик (Inno Setup, установка без прав администратора) и portable-архив, `SHA256SUMS.txt`.
- Лицензия MIT.

[Unreleased]: https://github.com/GulovM/island/compare/v1.7.1...HEAD
[1.7.1]: https://github.com/GulovM/island/compare/v1.7.0...v1.7.1
[1.7.0]: https://github.com/GulovM/island/compare/v1.6.1...v1.7.0
[1.6.1]: https://github.com/GulovM/island/compare/v1.6.0...v1.6.1
[1.6.0]: https://github.com/GulovM/island/compare/v1.5.0...v1.6.0
[1.5.0]: https://github.com/GulovM/island/compare/v1.4.0...v1.5.0
[1.4.0]: https://github.com/GulovM/island/compare/v1.3.1...v1.4.0
[1.3.1]: https://github.com/GulovM/island/compare/v1.3.0...v1.3.1
[1.3.0]: https://github.com/GulovM/island/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/GulovM/island/compare/v1.0.0...v1.2.0
[1.0.0]: https://github.com/GulovM/island/compare/v0.7.0...v1.0.0
[0.7.0]: https://github.com/GulovM/island/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/GulovM/island/compare/v0.5.2...v0.6.0
[0.5.2]: https://github.com/GulovM/island/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/GulovM/island/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/GulovM/island/compare/v0.4.4...v0.5.0
[0.4.4]: https://github.com/GulovM/island/compare/v0.4.3...v0.4.4
[0.4.3]: https://github.com/GulovM/island/compare/v0.4.2...v0.4.3
[0.4.2]: https://github.com/GulovM/island/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/GulovM/island/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/GulovM/island/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/GulovM/island/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/GulovM/island/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/GulovM/island/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/GulovM/island/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/GulovM/island/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/GulovM/island/releases/tag/v0.1.0
