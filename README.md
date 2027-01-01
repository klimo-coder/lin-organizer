# Lin Organizer 2.0.0

Бесплатный аналог **Reg Organizer** — нативное графическое приложение на чистом Rust (GTK3 в Linux, Win32 в Windows), **без браузера**, без Python, без фоновых служб и без рекламы.

## Разделы

| Раздел | Linux | Windows |
|---|---|---|
| Обзор системы | ОС, ядро, ОЗУ, диск, пакеты, аптайм | ОС, сборка, ОЗУ, диск, программы |
| Автозагрузка | XDG Autostart с резервной копией | `HKCU/HKLM Run/RunOnce` + `Startup` |
| Очистка мусора | кэш, миниатюры, корзина, APT | `%TEMP%`, `Windows\Temp`, WER, Prefetch |
| Программы и пакеты | **полное удаление**: `apt purge` + `autoremove`, остатки `dpkg --purge`, `snap remove --purge`, `flatpak uninstall` | **полное удаление**: `winget`, деинсталлятор из реестра, остатки |
| Службы | `systemctl` через `pkexec` | `sc` с запросом UAC |
| Настройки системы | `gsettings` (GNOME) | реестр Проводника/тем |
| Окружение | переменные сеанса | переменные сеанса |
| Антивирус | **ClamAV** по требованию (бесплатно, без рекламы) | **ClamWin / ClamAV** по требованию (бесплатно, без рекламы) |

Иконки и описания программ загружаются из Wikipedia/Iconify с кэшем и автономным режимом.

## Установка

### Ubuntu / Debian
```bash
sudo dpkg -i lin-organizer_2.0.0_amd64.deb
lin-organizer
```
Или портативный архив: `tar -xzf lin-organizer-2.0.0-linux-x86_64.tar.gz && ./lin-organizer`.
GTK3 подгружается динамически (`libgtk-3.so.0`), никаких dev-пакетов не требуется.

### Windows
- `LinOrganizer-2.0.0-winx64-Setup.exe` / `winx86-Setup.exe` — установка с ярлыками и пунктом удаления;
- `*-portable.exe` и `*.zip` — запуск без установки.

### Антивирус
- Windows: установите бесплатный **ClamWin** (https://www.clamwin.com/) — без рекламы и телеметрии; проверка запускается только по кнопке.
- Linux: для проверки установите бесплатный ClamAV: `sudo apt install clamav && sudo freshclam`. Проверка запускается только по кнопке, фоновых процессов нет.

### Проверка без изменений
```bash
lin-organizer --check
```
Выводит данные о системе и ничего не изменяет.
