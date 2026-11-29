<div align="center">

# CS2 Hybrid Optimizer

### Высокопроизводительный нативный оптимизатор Counter-Strike 2

[![Release](https://img.shields.io/github/v/release/eco1kd/cs2-hybrid-optimizer?style=for-the-badge&logo=github&logoColor=white&color=181717)](https://github.com/eco1kd/cs2-hybrid-optimizer/releases)
![Платформа](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![Язык](https://img.shields.io/badge/Rust-Native-dea584?style=for-the-badge&logo=rust&logoColor=white)
[![Лицензия](https://img.shields.io/badge/License-MIT-2ea44f?style=for-the-badge&logo=opensourceinitiative&logoColor=white)](https://github.com/eco1kd/cs2-hybrid-optimizer/blob/main/LICENSE)
![CS2](https://img.shields.io/badge/Counter--Strike%202-Оптимизировано-f0a04b?style=for-the-badge&logo=steam&logoColor=white)

### Устранение микрофризов - Стабильный фреймтайм - Идеальный Sub-Tick - Автономный файл ~1 МБ

| Выберите язык |
|:---:|
| **Русский** (текущий) &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; [**English**](./README.md) |

</div>

---

## О проекте

**CS2 Optimizer** — нативная, легковесная и полностью автономная Windows-утилита, переписанная с нуля на языке **Rust**.

Программа создана для устранения микрофризов, стабилизации времени кадра (0.1% и 1% Low FPS), минимизации сетевого инпут-лага и глубокой подготовки операционной системы к запуску **Counter-Strike 2**.

Благодаря переходу на Rust проект больше **не требует**:
- Установленного Python
- Сторонних DLL библиотек рядом с файлом
- Долгой распаковки через PyInstaller

Вы получаете **один чистый `.exe` файл размером ~1 МБ**, который стартует за 5 миллисекунд и не вызывает ложных срабатываний антивирусов.

---

## Архитектура

| Компонент | Назначение | Технологии |
| --- | --- | --- |
| Ядро программы | Безопасная работа с памятью и максимальная производительность | `Rust 2021`, `windows-sys`, `winreg`, `ntdll`, `kernel32` |
| Снимок и откат (Snapshot Engine) | Автоматическое сохранение исходного состояния и полный откат всех твиков | JSON-снимок (`optimizer_backup.json`), `serde`, прямое восстановление реестра и плана питания |
| Слой ядра NT | Сброс Standby List, блокировка ядра в RAM и таймер ~0.5 мс | Нативный Windows NT API (`NtSetSystemInformation`, `NtSetTimerResolution`, `DisablePagingExecutive`) |
| Сетевой уровень | Отключение алгоритма Нагла (`TcpAckFrequency = 1`, `TCPNoDelay = 1`) и сетевого троттлинга MMCSS | Реестр Windows (`Tcpip\Parameters\Interfaces`, `SystemProfile`) |
| Игровая интеграция | Поиск CS2 по всем дискам, безопасный Sub-Tick autoexec, P-Core Affinity | Парсинг Steam VDF, `steam.exe -applaunch 730`, Win32 Toolhelp32, `SetProcessAffinityMask` |

---

## Возможности

### Снимок и откат (Undo / Revert)
- **Автоматический снимок системы**: При первом запуске утилита сохраняет точные значения реестра (TCP, MMCSS, приоритеты, GameBar), текущую схему питания и бэкап autoexec в файл `optimizer_backup.json`.
- **Откат в один клик**: Пункт меню №2 или запуск с флагом `--revert` полностью возвращают все измененные параметры Windows и файл `autoexec.cfg` к исходному состоянию до оптимизатора.
- **Режим чистки без твиков**: Пункт меню №3 или флаг `--clean-only` выполняет только зачистку шейдеров и сброс Standby List без модификации реестра.

### Кэш и память
- **Сброс GPU-кэша**: Очистка шейдеров D3DSCache, NVIDIA DXCache/GLCache/ComputeCache, AMD DxCache/DxcCache/OglCache/VkCache и Intel ShaderCache.
- **Очистка Steam Shader Cache**: Удаление устаревших данных кэша AppID 730 из `steamapps/shadercache/730`.
- **Сброс RAM Standby List**: Вызов системного вызова NT с правами `SeProfileSingleProcessPrivilege` для освобождения памяти в standby-листе без принудительного тримминга активных фоновых программ.
- **Безопасная блокировка ядра NT в RAM**: Установка `DisablePagingExecutive = 1` только при наличии **$\ge$ 16 ГБ ОЗУ** (проверка через `GlobalMemoryStatusEx`). На системах с меньшим объемом памяти твик автоматически пропускается для гарантированной защиты от BSOD (`PAGE_FAULT_IN_NONPAGED_AREA`).
- **Высокоточный системный таймер**: Запрос и удержание максимальной точности таймера ~0.5мс с защитой через `SetConsoleCtrlHandler` (гарантированное восстановление таймера даже при закрытии окна по крестику или Ctrl+C).

### Система и сеть
- **Оптимизация задержки TCP**: Отключение алгоритма Нагла на всех сетевых адаптерах для мгновенной отправки пакетов в Sub-Tick.
- **Профиль MMCSS**: Установка `SystemResponsiveness = 0` (100% CPU для игры) и `NetworkThrottlingIndex = 0xffffffff` (снятие сетевых ограничений).
- **Win32PrioritySeparation**: Настройка значения `0x26` для максимального приоритета активного окна.
- **Схема питания**: Блокировка режима "Высокая производительность" для исключения троттлинга процессора.
- **Fullscreen Optimizations**: Отключение DWM-оптимизации полного экрана для снижения инпут-лага.
- **Сброс DNS**: Очистка DNS-кэша перед поиском матча.
- **100% нативный код**: Полный отказ от внешних `wmic` и `taskkill` — обнаружение ядер и завершение процессов происходят мгновенно через Win32 API.

### Запуск CS2 и фоновый бустер
- **Поиск на всех дисках**: Автоматическое обнаружение игры на любом SSD через реестр и `libraryfolders.vdf`.
- **Безопасный Sub-Tick `autoexec.cfg`**: Инъекция изолированного оптимизированного блока с актуальным рейтом `rate 1000000`. Ваши личные бинды, прицел и сенса остаются **нетронутыми**.
- **P-Core Affinity для гибридных CPU**: Автоматический расчет маски производительных ядер (P-Cores) для исключения спайков фреймтайма на процессорах Intel 12th-14th+ Gen.
- **Запуск через Steam AppLaunch**: Запуск через команду `steam.exe -applaunch 730` с гарантированной передачей параметров в движок.
- **Нативный C/Rust процесс-бустер**: Фоновый поток отслеживает запуск `cs2.exe`, блокирует High Priority и привязывает процесс к P-ядрам.

---

## Сборка программы

### Требования
* Установленный [Rust](https://rustup.rs/) (cargo и rustc)

### Сборка в один клик (Windows)
Запустите `build.bat` или выполните команду:
```cmd
cargo build --release
```
Готовый оптимизированный исполняемый файл появится в:
```text
target/release/cs2-optimizer.exe
```

---

## Инструкция по использованию

1. Скачайте `cs2-optimizer.exe` из раздела [Releases](../../releases).
2. Запустите от имени администратора.
3. Выберите язык (English / Русский).
4. Ознакомьтесь с отчётом очистки и нажмите `Y` или `Enter` для запуска Counter-Strike 2.
5. Не закрывайте окно консоли во время матча, чтобы поддерживать активность высокоточного таймера ~0.5мс.

---

## Безопасность

Проект:
- **Не внедряется** в память процесса `cs2.exe`
- **Не изменяет** исполняемые файлы игры
- **Не перехватывает** функции VAC
- Полностью безопасен и совместим с Valve Anti-Cheat.

---

## Лицензия

MIT License
