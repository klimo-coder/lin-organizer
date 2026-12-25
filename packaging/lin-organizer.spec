Name:           lin-organizer
Version:        1.0.0
Release:        1
Summary:        Бесплатный аналог Reg Organizer
License:        MIT
Group:          Applications/System
URL:            https://example.org/lin-organizer
BuildArch:      x86_64
Requires:       curl
Source0:        lin-organizer
Source1:        lin-organizer.desktop
Source2:        lin-organizer.svg
Source3:        README.md
%description
Бесплатный аналог Reg Organizer: управление автозагрузкой, очистка
кэша, пакеты, службы, настройки системы, иконки и описания программ
из Wikipedia и Iconify.
%install
mkdir -p %{buildroot}/usr/bin %{buildroot}/usr/share/applications %{buildroot}/usr/share/icons/hicolor/scalable/apps %{buildroot}/usr/share/doc/lin-organizer
install -m 755 %{SOURCE0} %{buildroot}/usr/bin/lin-organizer
install -m 644 %{SOURCE1} %{buildroot}/usr/share/applications/lin-organizer.desktop
install -m 644 %{SOURCE2} %{buildroot}/usr/share/icons/hicolor/scalable/apps/lin-organizer.svg
install -m 644 %{SOURCE3} %{buildroot}/usr/share/doc/lin-organizer/README.md
%files
/usr/bin/lin-organizer
/usr/share/applications/lin-organizer.desktop
/usr/share/icons/hicolor/scalable/apps/lin-organizer.svg
/usr/share/doc/lin-organizer/README.md
%post
if [ -x /usr/bin/update-desktop-database ]; then update-desktop-database /usr/share/applications >/dev/null 2>&1 || true; fi
if [ -x /usr/bin/gtk-update-icon-cache ]; then gtk-update-icon-cache -q /usr/share/icons/hicolor >/dev/null 2>&1 || true; fi
%changelog
* Fri Dec 25 2026 Lin Organizer <lin-organizer@local> - 1.0.0-1
- Первый выпуск
