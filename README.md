# Discord WebView

Неофициальная оболочка Discord для Windows x64. Приложение на Rust открывает веб-клиент Discord в Microsoft Edge WebView2. Крестик скрывает окно в системный трей. Щелчок по значку возвращает окно, а пункт «Выйти» в контекстном меню завершает приложение.

## Сборка и запуск

Для сборки на Windows x64 нужны Rust stable с инструментами MSVC, Visual Studio Build Tools с компонентами C++ для классических приложений и Windows SDK. Для запуска нужен Microsoft Edge WebView2 Runtime и доступ к Discord по сети.

В PowerShell из каталога с `Cargo.toml` выполните команды

```powershell
cargo build --release --locked
.\target\release\discord-webview.exe
```

Cargo загружает зависимости при первой сборке. Их версии зафиксированы в `Cargo.lock`. WebView2 хранит профиль приложения в `%LOCALAPPDATA%\DiscordWebView\Profile`.

## Файлы проекта

В `src/main.rs` находится код окна, навигации и трея. Скрипт `build.rs` встраивает значок из `assets/app.ico` в исполняемый файл. Значок взят из сборки [Discord Portable 1.0.9259-28](https://github.com/portapps/discord-portable/releases/tag/1.0.9259-28). Файл `assets/icon.rgba` содержит его версию размером 32 × 32 для окна и трея.
