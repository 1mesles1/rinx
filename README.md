# rinx (v0.6.0)

[English](#english) | [Русский](#русский)

---

## English

**rinx** is a lightweight, fast, and minimalist TUI (Terminal User Interface) e-book reader for `.fb2` files, written in Rust using the `ratatui` and `crossterm` libraries. Perfect for those who prefer to stay in the terminal and value high performance.

*This is a personal project built for learning Rust. If it compiles and runs—it's already a win.*

### Screenshots
[<img src="screenshots/01.png" width="400">](screenshots/01.png) [<img src="screenshots/02.png" width="400">](screenshots/02.png)
[<img src="screenshots/03.png" width="400">](screenshots/03.png) [<img src="screenshots/04.png" width="400">](screenshots/04.png)

### Features
* **Localization**: Full support for both **English** and **Russian** languages.
* **Neural Voice Reading (Piper TTS)**: Gapless line-by-line speech synthesis (`Shift+V`) with background RAM pre-buffering, real-time line highlighting, automatic page turns, and voice/speed selection in settings (`o`).
* **Audiobook Export**: Background export of the current chapter or the entire book (single file or split by chapters) into `.ogg` or `.mp3` with metadata tags (`Shift+A`) and live status bar progress `[REC: %]`.
* **Smart Library**: Automatic directory scanning with support for book series and sequence numbering.
* **Smart Sorting**: Switch sorting modes (Author / Series / Title) on the fly with the `s` key while keeping the focus on the current book.
* **Live Search**: Instant book list filtering by any field (author, title, series) directly within the library view.
* **Progress Tracking**: Automatic reading position saving for every single book.
* **Bookmark System**: Quick bookmark tagging (`m`) and an interactive bookmark manager (`Shift+M`) with text preview.
* **Archive Support**: Direct reading from `.zip` archives without manual extraction.
* **Full-Text Search**: Blazing-fast in-book search with syntax highlighting and result navigation.
* **Interactive Footnotes**: Press `f` to view footnotes in an adaptive, centered pop-up window with independent scrolling. All footnotes are also listed at the end of the book.
* **Rich Layout**: Interactive Table of Contents (TOC), multi-encoding support (UTF-8, CP1251), and optimized line rendering (only visible lines are drawn).
* **Customization**: On-the-fly UI color theme switching (`c`) and text block width adjustments (`+` / `-`).
* **Download**: Download and open a book directly from the Internet.

### Configuration
Library data and layout settings are stored locally in:
`~/.config/rinx/library.json`

### Optional Requirements (TTS & Audio Export)
* `piper-tts` + `.onnx` voice models in `/usr/share/piper-voices` or `~/.local/share/piper-voices`
* `alsa-utils` (`aplay`) for audio playback
* `ffmpeg` (with `libvorbis` / `libmp3lame`) for exporting audiobooks to `.ogg` / `.mp3`

### Usage
```bash
# Run from the source directory with a specific file
cargo run -- /path/to/book.fb2

# Run compiled binary with a file
rinx /path/to/book.fb2

# Run library manager
rinx
```

### Installation (Arch Linux)
```bash
git clone https://github.com/1mesles1/rinx
cd rinx
makepkg -si
```

### Keybindings
* `?` — Open Help menu
* `o` — Open Settings (paths, language, Piper voice & speech speed)
* `V` (`Shift+V`) — Toggle neural voice reading (Piper TTS)
* `A` (`Shift+A`) — Export chapter or full book to `.ogg` / `.mp3`
* `f` — Open interactive Footnote popup
* `s` — Toggle library sorting modes
* `m` — Add bookmark
* `M` (`Shift+M`) — Open Bookmark manager

---

## Русский

**rinx** — легковесный, быстрый и минималистичный TUI-ридер для электронных книг в формате `.fb2`, написанный на Rust с использованием библиотек `ratatui` и `crossterm`. Идеально подходит для тех, кто предпочитает не покидать терминал и ценит высокую скорость работы.

*Это просто проект для изучения Rust. Если запускается — уже хорошо.*

### Особенности
* **Локализация**: Полная поддержка **английского** и **русского** языков интерфейса.
* **Нейросетевая озвучка (Piper TTS)**: Бесшовное построчное чтение вслух (`Shift+V`) с предбуферизацией в RAM, подсветкой текущей строки, автоперелистыванием страниц и выбором голоса/скорости в настройках (`o`).
* **Экспорт аудиокниг**: Фоновое сохранение текущей главы или всей книги (одним файлом или с разбивкой по главам) в `.ogg` или `.mp3` с метаданными (`Shift+A`) и индикатором прогресса `[REC: %]` в статус-баре.
* **Умная библиотека**: Автоматическое сканирование директорий, поддержка циклов (серий) книг и их нумерации.
* **Умная сортировка**: Переключение режимов (Автор / Цикл / Название) кнопкой `s` с сохранением текущего фокуса на книге.
* **Живой поиск**: Быстрая фильтрация списка книг по любому полю (автор, название, серия) прямо в окне выбора.
* **Управление прогрессом**: Автоматическое сохранение позиции чтения для каждой книги.
* **Система закладок**: Быстрое добавление меток (`m`) и удобный менеджер закладок (`Shift+M`) с предпросмотром текста.
* **Поддержка архивов**: Прямое чтение книг из `.zip` файлов без необходимости ручной распаковки.
* **Полнотекстовый поиск**: Мгновенный поиск по книге с подсветкой совпадений и навигацией по результатам.
* **Интерактивные сноски**: Просмотр сносок по клавише `f` во всплывающем адаптивном окне по центру экрана со своим скроллингом. Полный список сносок также доступен в конце книги отдельной главой.
* **Гибкая навигация**: Интерактивное оглавление (TOC), поддержка различных кодировок (UTF-8, CP1251) и оптимизированная отрисовка только видимых строк.
* **Кастомизация**: Смена цветовых схем интерфейса на лету (`c`) и регулировка ширины текстового блока (`+` / `-`).
* **Скачивание**: Скачивание и открытие книги напрямую из сети.

### Конфигурация
База данных библиотеки и настройки конфигурации хранятся в:
`~/.config/rinx/library.json`

### Опциональные зависимости (озвучка и экспорт аудио)
* `piper-tts` и голосовые модели `.onnx` в `/usr/share/piper-voices` или `~/.local/share/piper-voices`
* `alsa-utils` (`aplay`) для воспроизведения звука
* `ffmpeg` (с поддержкой `libvorbis` / `libmp3lame`) для сохранения аудиокниг в `.ogg` / `.mp3`

### Запуск
```bash
# Запуск из папки проекта с указанием книги
cargo run -- путь_к_файлу.fb2

# Запуск скомпилированного бинарника с указанием книги
rinx путь_к_файлу.fb2

# Запуск библиотеки
rinx
```

### Установка (Arch Linux)
```bash
git clone https://github.com/1mesles1/rinx
cd rinx
makepkg -si
```

### Горячие клавиши
* `?` — Показать меню справки
* `o` — Открыть настройки (пути, язык, голос Piper и скорость речи)
* `V` (`Shift+V`) — Включить / остановить нейросетевую озвучку (Piper TTS)
* `A` (`Shift+A`) — Сохранить главу или всю книгу в `.ogg` / `.mp3`
* `f` — Открыть всплывающее окно сноски
* `s` — Смена режима сортировки в библиотеке
* `m` — Добавить закладку
* `M` (`Shift+M`) — Открыть менеджер закладок

