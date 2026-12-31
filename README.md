# Lin Organizer 1.1.0

Минимальный бесплатный аналог **Reg Organizer** на чистом Bash. Без браузера, без компиляции, без фоновых служб и без нагрузки на компьютер.

## Что умеет

- **Обзор системы**: ОС, ядро, среда, аптайм, ОЗУ, диск, число пакетов.
- **Автозагрузка**: список `.desktop`, включение/отключение через локальную копию в `~/.config/autostart` (системные файлы не трогаются).
- **Полное удаление программ в Ubuntu**: `apt-get purge` + `autoremove`, остатки конфигов `dpkg --purge`, а также `snap remove` и `flatpak uninstall`. Перед удалением — подтверждение и запрос прав через `pkexec`.
- **Очистка мусора**: миниатюры, кэш приложений, корзина, недавние файлы, кэш APT.
- **Службы**: просмотр и запуск/остановка/перезапуск через `systemctl`.
- **Настройки GNOME**: несколько простых переключателей `gsettings`.
- **Окружение**: переменные текущего сеанса.

## Установка

### Ubuntu / Debian

```bash
sudo dpkg -i lin-organizer_1.1.0_all.deb
lin-organizer
```

Или без пакета:

```bash
cp lin-organizer.sh ~/.local/bin/lin-organizer
chmod +x ~/.local/bin/lin-organizer
lin-organizer
```

Требуется `zenity` (`sudo apt install zenity` — уже стоит в Ubuntu).

### Windows

Распакуйте `LinOrganizer-1.1.0-win.zip`, установите [Git for Windows](https://git-scm.com/download/win) и запустите `Install.bat` (создаёт ярлык) или `bash lin-organizer.sh`. Окна рисует встроенный PowerShell (WinForms), удаление программ — через `winget`.

## Проверка без изменений

```bash
bash lin-organizer.sh --check
```

Показывает сведения о системе и ничего не изменяет.
