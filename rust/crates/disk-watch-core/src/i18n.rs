//! Interface language, shared by every ACDF process.
//!
//! ACDF keeps its Chinese and English strings inline at each call site; Russian is provided by a
//! centralized English-to-Russian dictionary used by [`tr!`]. The selected language is
//! process-global because it is a single user preference read from
//! [`Config`](crate::Config), not a per-request parameter — the daemon sets it
//! once at startup and again whenever the config is saved or reloaded.
//!
//! Anything that crosses the IPC boundary as *data* (alert wire lines, rank
//! entries, log records) stays language-neutral; only what a human reads is
//! translated, and it is translated by whichever process renders it.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[repr(u8)]
pub enum Lang {
    /// Simplified Chinese — retained as the original default language.
    #[default]
    #[serde(rename = "zh-CN", alias = "zh", alias = "zh-Hans", alias = "chinese")]
    Zh = 0,
    #[serde(rename = "en", alias = "en-US", alias = "english")]
    En = 1,
    #[serde(rename = "ru", alias = "ru-RU", alias = "russian")]
    Ru = 2,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::Zh, Lang::En, Lang::Ru];

    /// BCP-47-ish tag as persisted in `config.json`.
    pub fn tag(self) -> &'static str {
        match self {
            Lang::Zh => "zh-CN",
            Lang::En => "en",
            Lang::Ru => "ru",
        }
    }

    /// Endonym, so the picker is readable in whichever language is active.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::Zh => "中文",
            Lang::En => "English",
            Lang::Ru => "Русский",
        }
    }

    /// Lenient tag parse: anything starting with `zh`/`en` counts, so an
    /// installer or a hand-edited config need not know the exact spelling.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let tag = tag.trim().to_ascii_lowercase();
        if tag.starts_with("zh") || tag.starts_with("chinese") || tag == "cn" {
            Some(Lang::Zh)
        } else if tag.starts_with("en") {
            Some(Lang::En)
        } else if tag.starts_with("ru") || tag.starts_with("russian") {
            Some(Lang::Ru)
        } else {
            None
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or_default()
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(Lang::Zh as u8);

/// Language every [`tr!`] in this process resolves against.
pub fn lang() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::En,
        2 => Lang::Ru,
        _ => Lang::Zh,
    }
}

pub fn set_lang(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

static SWITCH_LOCK: Mutex<()> = Mutex::new(());

struct Restore(Lang);

impl Drop for Restore {
    fn drop(&mut self) {
        set_lang(self.0);
    }
}

/// Render something in one specific language, then restore the process
/// language. Calls are serialised, so parallel test threads cannot observe each
/// other's switch — which is the whole reason a global is safe here.
pub fn with_lang<R>(lang: Lang, render: impl FnOnce() -> R) -> R {
    let _serialise = SWITCH_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _restore = Restore(self::lang());
    set_lang(lang);
    render()
}

/// Select Chinese, English or Russian. Existing two-language call sites
/// remain unchanged; Russian is translated from the English source string.
/// Convert English UI strings to Russian while preserving the original value type.
#[doc(hidden)]
pub trait IntoRussian { fn into_russian(self) -> Self; }
impl<'a> IntoRussian for &'a str { fn into_russian(self) -> Self { russian_static(self).unwrap_or(self) } }
impl IntoRussian for String { fn into_russian(self) -> Self { if let Some(v)=russian_static(&self) { v.to_string() } else { russian_dynamic(self) } } }
fn russian_static(text: &str) -> Option<&'static str> {
    match text {
        "Keeps measuring, ranking and recording, but sends no system notification. The tray menu toggles it too." => Some("Продолжает измерения, построение рейтинга и запись истории, но не отправляет системные уведомления. Режим также переключается через меню в системном трее."),
        "(no script output)" => Some("(скрипт не вывел данных)"),
        "8.5MB/s sustained 5s\npwsh=7.9 | edge=0.3" => Some("8,5 МБ/с в течение 5 с\npwsh=7.9 | edge=0.3"),
        "1 hour" => Some("1 час"),
        "180s window" => Some("Окно 180 с"),
        "24 hours" => Some("24 часа"),
        "3 days" => Some("3 дня"),
        "6 hours" => Some("6 часов"),
        "7 days" => Some("7 дней"),
        "A RAM disk is volatile: its contents vanish on reboot, and the logon Ensure step or the next Redeploy recreates it." => Some("RAM-диск энергозависим: его содержимое исчезает после перезагрузки. При следующем входе в систему или повторном развертывании он создаётся заново."),
        "A whitelisted process is still measured and ranked; it just stops notifying" => Some("Процесс из белого списка по-прежнему измеряется и попадает в рейтинг, но уведомления о нём не показываются."),
        "ACDF alert" => Some("Предупреждение ACDF"),
        "ACDF log protection" => Some("Защита журналов ACDF"),
        "ACDF · silent mode" => Some("ACDF · тихий режим"),
        "About" => Some("О программе"),
        "Add" => Some("Добавить"),
        "Administrator rights required" => Some("Требуются права администратора"),
        "Alert" => Some("Предупреждение"),
        "Alert cooldown" => Some("Пауза между уведомлениями"),
        "Alerts and notifications" => Some("Предупреждения и уведомления"),
        "Alerts today" => Some("Предупреждений сегодня"),
        "All time" => Some("За всё время"),
        "App read" => Some("Чтение приложением"),
        "App scanning the disk" => Some("Приложение сканирует диск"),
        "App write" => Some("Запись приложением"),
        "App writing hard" => Some("Приложение активно записывает"),
        "Appends every alert to stats.jsonl for later analysis." => Some("Добавляет каждое предупреждение в stats.jsonl для последующего анализа."),
        "Applies and saves immediately, and also sets the language of the notifications." => Some("Применяется и сохраняется сразу; язык уведомлений также меняется."),
        "Asked the daemon to reload the whitelist" => Some("Отправлен запрос фоновой службе на обновление белого списка"),
        "Automatic guarding stopped" => Some("Автоматическая защита остановлена"),
        "Automatic guarding stopped. An already installed interception stays in place and is not removed." => Some("Автоматическая защита остановлена. Уже установленный перехват остаётся на месте и не удаляется."),
        "Autostart configuration failed" => Some("Не удалось настроить автозапуск"),
        "Autostart could not be registered; every other setting was saved." => Some("Не удалось зарегистрировать автозапуск; остальные настройки сохранены."),
        "Autostart registered" => Some("Автозапуск зарегистрирован"),
        "Autostart updated" => Some("Автозапуск обновлён"),
        "Cancel" => Some("Отмена"),
        "Checking the monitor state, one moment" => Some("Проверяем состояние мониторинга…"),
        "Close every Codex process first. A failure is never reported as success." => Some("Сначала закройте все процессы Codex. Ошибка никогда не выдаётся за успешное выполнение."),
        "Codex log files on disk" => Some("Файлы журналов Codex на диске"),
        "Codex not running" => Some("Codex не запущен"),
        "Codex protection" => Some("Защита Codex"),
        "Codex running" => Some("Codex запущен"),
        "Config" => Some("Конфигурация"),
        "Configuration timed out · monitor restarted" => Some("Время ожидания настройки истекло · монитор перезапущен"),
        "Configuration was interrupted · monitor restored" => Some("Настройка прервана · монитор восстановлен"),
        "Configuring autostart…" => Some("Настройка автозапуска…"),
        "Configuring startup · accept the UAC prompt" => Some("Настройка запуска · подтвердите запрос UAC"),
        "Connection failed" => Some("Не удалось подключиться"),
        "Conservative estimate" => Some("Осторожная оценка"),
        "Copied to the clipboard" => Some("Скопировано в буфер обмена"),
        "Copy the error" => Some("Скопировать ошибку"),
        "Could not add" => Some("Не удалось добавить"),
        "Could not remove" => Some("Не удалось удалить"),
        "Creating the volume needs one UAC prompt · close every Codex process first" => Some("Для создания тома потребуется один запрос UAC · сначала закройте все процессы Codex"),
        "Data" => Some("Данные"),
        "Database" => Some("База данных"),
        "Deploy" => Some("Развернуть"),
        "Deploy Codex protection" => Some("Развернуть защиту Codex"),
        "Deploy failed · expand for the output" => Some("Не удалось развернуть · раскройте подробности вывода"),
        "Deploy output" => Some("Вывод развертывания"),
        "Deploying symlinks Codex's logs_*.sqlite onto a real RAM disk (R: by default) so log writes stop reaching the SSD, and wraps the codex launcher so the volume is ready before every start. The state, goals and memories databases are untouched. If no RAM-disk tool is found, OSFMount is installed via winget first." => Some("Перенаправляет файлы logs_*.sqlite Codex на настоящий RAM-диск (по умолчанию R:), чтобы журналы не записывались на SSD, и добавляет обёртку запуска Codex, которая подготавливает том перед каждым запуском. Базы state, goals и memories не затрагиваются. Если утилита RAM-диска не найдена, сначала устанавливается OSFMount через winget."),
        "Deploying: the RAM-disk tool may have to be downloaded and the volume created. This takes a while — choose Yes on the UAC prompt." => Some("Выполняется развертывание: может потребоваться загрузка утилиты RAM-диска и создание тома. Это займёт некоторое время — подтвердите запрос UAC."),
        "Deploying…" => Some("Развертывание…"),
        "Disk read burst" => Some("Резкий всплеск чтения диска"),
        "Disk write burst" => Some("Резкий всплеск записи на диск"),
        "Dismount" => Some("Отключить том"),
        "Dismount RAM disk" => Some("Отключить RAM-диск"),
        "Dismount the RAM disk" => Some("Отключить RAM-диск"),
        "Dismounting the RAM disk…" => Some("Отключение RAM-диска…"),
        "Dismounting…" => Some("Отключение…"),
        "Dismounts R: right now" => Some("Немедленно отключает R:"),
        "ETW attribution" => Some("Атрибуция через ETW"),
        "ETW configured · waiting for the elevated task" => Some("ETW настроен · ожидание задачи с повышенными правами"),
        "ETW disk" => Some("Диск ETW"),
        "ETW disk tracing" => Some("Трассировка дисковой активности ETW"),
        "ETW exact" => Some("Точный учёт ETW"),
        "ETW exact attribution" => Some("Точная атрибуция через ETW"),
        "ETW is live: each process total comes from kernel DiskIO events, so attribution is exact. Whatever cannot be attributed is reported separately as Unattributed." => Some("ETW работает: объём для каждого процесса рассчитывается по событиям DiskIO ядра, поэтому атрибуция точная. Всё, что не удалось отнести к процессам, отдельно отображается как «Не распределено»."),
        "ETW is live: per-process figures come from kernel DiskIO events and are the bytes that process actually put on the physical disk, so they compare directly with the whole-disk throughput." => Some("ETW работает: значения по процессам получены из событий DiskIO ядра и показывают объём, фактически записанный процессом на физический диск. Их можно напрямую сравнивать с общей скоростью диска."),
        "ETW is not live: per-process figures come from PDH logical counters, which include I/O absorbed by the system cache. They can exceed the physical throughput and are only a lead worth checking. Turn on ETW disk tracing in Settings for exact attribution." => Some("ETW не работает: значения по процессам берутся из логических счётчиков PDH, которые включают операции, обработанные системным кэшем. Они могут превышать физическую скорость диска и подходят только для предварительного поиска источника. Для точной атрибуции включите трассировку диска ETW в настройках."),
        "ETW is not live: process totals are a conservative proportional estimate from PDH logical counters and may under- or overstate a single process; the difference all goes to Unattributed. Turn on ETW disk tracing in Settings for exact attribution." => Some("ETW не работает: объёмы по процессам являются осторожной пропорциональной оценкой на основе логических счётчиков PDH и могут быть как меньше, так и больше фактических значений. Разница относится к категории «Не распределено». Для точной атрибуции включите трассировку диска ETW в настройках."),
        "ETW is on and collecting" => Some("ETW включён и собирает данные"),
        "ETW needs administrator rights: save the settings and accept UAC" => Some("Для ETW нужны права администратора: сохраните настройки и подтвердите запрос UAC"),
        "ETW off" => Some("ETW выключен"),
        "Enable log protection" => Some("Включить защиту журналов"),
        "Enabled: the log interception is installed automatically and hits are counted." => Some("Включено: перехват журналов устанавливается автоматически, количество срабатываний подсчитывается."),
        "English" => Some("Английский"),
        "Fetching data for the selected range" => Some("Загрузка данных за выбранный период"),
        "Fetching the selected range" => Some("Загрузка выбранного периода"),
        "Full log: %LOCALAPPDATA%\\ACDF\\last-deploy.log" => Some("Полный журнал: %LOCALAPPDATA%\\ACDF\\last-deploy.log"),
        "Guardian disabled" => Some("Guardian отключён"),
        "Handles discovered" => Some("Обнаружено дескрипторов"),
        "IPC address" => Some("Адрес IPC"),
        "IPC connection is healthy" => Some("Соединение IPC работает"),
        "Inspect logs size" => Some("Проверить размер журналов"),
        "Install tool and deploy" => Some("Установить утилиту и развернуть"),
        "Install tool and deploy installs OSFMount through winget." => Some("Команда «Установить утилиту и развернуть» устанавливает OSFMount через winget."),
        "Installs OSFMount via winget when no tool is found" => Some("Устанавливает OSFMount через winget, если утилита не найдена"),
        "Installs a BEFORE INSERT trigger on logs_N.sqlite so a log insert still returns success but keeps no row, and attaches a read-only Frida observer to count hits. The trigger touches the logs database only: state, goals and memories are never opened or modified." => Some("Устанавливает триггер BEFORE INSERT в logs_N.sqlite: операция добавления записи возвращает успешный результат, но строка не сохраняется. Для подсчёта срабатываний подключается наблюдатель Frida только для чтения. Триггер затрагивает исключительно базу журналов; базы state, goals и memories не открываются и не изменяются."),
        "Interface language changed" => Some("Язык интерфейса изменён"),
        "Language" => Some("Язык"),
        "Links logs_*.sqlite onto a real RAM disk" => Some("Перенаправляет logs_*.sqlite на настоящий RAM-диск"),
        "Live handles" => Some("Активные дескрипторы"),
        "Live monitor" => Some("Мониторинг в реальном времени"),
        "Live processes" => Some("Активные процессы"),
        "Loaded the configuration currently in effect" => Some("Загружена действующая конфигурация"),
        "Loading" => Some("Загрузка"),
        "Log alerts to disk" => Some("Записывать предупреждения на диск"),
        "Log protection enabled" => Some("Защита журналов включена"),
        "Log rows" => Some("Строки журнала"),
        "Log-file NT I/O" => Some("Операции NT I/O с файлами журналов"),
        "Logical bytes" => Some("Логический объём"),
        "Logical hits" => Some("Логические срабатывания"),
        "Makes the daemon re-read whitelist.txt, so an external edit takes effect at once." => Some("Заставляет фоновую службу повторно прочитать whitelist.txt, поэтому внешние изменения применяются сразу."),
        "Mapped views" => Some("Отображения памяти"),
        "Measuring" => Some("Измерение"),
        "Monitor" => Some("Монитор"),
        "Monitor offline · read the local config file" => Some("Монитор недоступен · чтение локального файла конфигурации"),
        "Monitor service not connected" => Some("Нет подключения к службе мониторинга"),
        "Monitor started" => Some("Монитор запущен"),
        "No RAM-disk tool installed" => Some("Утилита RAM-диска не установлена"),
        "No active process" => Some("Нет активных процессов"),
        "No alerts" => Some("Нет предупреждений"),
        "No data yet" => Some("Пока нет данных"),
        "No threshold has been exceeded long enough" => Some("Ни один порог не был превышен в течение достаточного времени"),
        "Notifies once when a logs_*.sqlite file appears or is renamed. It judges no write rate, and never modifies a file or kills a process." => Some("Один раз уведомляет о появлении или переименовании файла logs_*.sqlite. Не оценивает скорость записи, не изменяет файлы и не завершает процессы."),
        "Notify about new Codex log files" => Some("Уведомлять о новых файлах журналов Codex"),
        "Observer sessions" => Some("Сеансы наблюдателя"),
        "Off by default. While off, the whole-disk read total never raises an alert and only per-app ETW read alerts remain." => Some("По умолчанию выключено. В этом состоянии общий объём чтения диска не вызывает предупреждений; остаются только предупреждения ETW по отдельным приложениям."),
        "Off by default. While off, the whole-disk write total never raises an alert and only per-app ETW write alerts remain, so an aggregate figure never stands in for real attribution." => Some("По умолчанию выключено. В этом состоянии общий объём записи диска не вызывает предупреждений; остаются только предупреждения ETW по отдельным приложениям, поэтому общие показатели не подменяют реальную атрибуцию."),
        "One process has to stay above the threshold to raise an alert. The alert reports its average rate over the episode; the sustain seconds come from the whole-disk thresholds above." => Some("Для предупреждения один процесс должен непрерывно превышать порог. В предупреждении показывается его средняя скорость за весь период превышения; длительность берётся из настроек общих порогов диска выше."),
        "Only INSERTs into logs_*.sqlite are intercepted; the state, goals and memories databases are never modified" => Some("Перехватываются только операции INSERT в logs_*.sqlite; базы state, goals и memories никогда не изменяются"),
        "Open the full log" => Some("Открыть полный журнал"),
        "Open the tools folder" => Some("Открыть папку tools"),
        "Opened the logs-size watcher; it keeps refreshing." => Some("Открыто окно наблюдения за размером журналов; данные обновляются автоматически."),
        "Operation failed · details on the Codex page" => Some("Операция не выполнена · подробности на странице Codex"),
        "PDH estimate" => Some("Оценка PDH"),
        "PDH poll period. Shorter means a finer curve and slightly more CPU; the GUI follows this period on its own, so there is nothing else to set." => Some("Интервал опроса PDH. Чем он меньше, тем точнее график, но немного выше нагрузка на процессор. Интерфейс автоматически подстраивается под этот интервал."),
        "Paths and diagnostics" => Some("Пути и диагностика"),
        "Per-app thresholds" => Some("Пороги для отдельных приложений"),
        "Per-process attribution" => Some("Атрибуция по процессам"),
        "Physical disk throughput" => Some("Скорость физического диска"),
        "Physical-disk throughput, per-process attribution and recent alerts" => Some("Скорость физического диска, атрибуция по процессам и последние предупреждения"),
        "PowerShell autostart configuration is not supported on this platform" => Some("Настройка автозапуска PowerShell не поддерживается на этой платформе"),
        "PowerShell elevation is not supported on this platform" => Some("Повышение прав PowerShell не поддерживается на этой платформе"),
        "PowerShell not found" => Some("PowerShell не найден"),
        "Press Save again; if it still fails, use Start service on the Monitor page." => Some("Нажмите «Сохранить» ещё раз. Если ошибка повторится, используйте «Запустить службу» на странице «Монитор»."),
        "Process" => Some("Процесс"),
        "Process name, e.g. chrome.exe" => Some("Имя процесса, например chrome.exe"),
        "Processes on this list never raise a notification" => Some("Процессы из этого списка никогда не вызывают уведомлений"),
        "Protection deployed" => Some("Защита развёрнута"),
        "Protection off" => Some("Защита выключена"),
        "Protection on" => Some("Защита включена"),
        "Protection reverted" => Some("Защита отменена"),
        "Pure observation of the identified logs_N.sqlite/-wal/-shm handles: an NT write submission means the API accepted a write request, a flush means the flush returned success, and a mapped view is not a disk write by itself. Kernel cache and mapped write-back still need the elevated ETW verifier to confirm." => Some("Наблюдение только за обнаруженными дескрипторами logs_N.sqlite/-wal/-shm: отправка NT-запроса на запись означает, что API принял запрос; flush означает успешное завершение сброса; само по себе отображение файла в память не является записью на диск. Для проверки записи через кэш ядра и сброса отображённых страниц требуется проверка ETW с повышенными правами."),
        "Quit" => Some("Выход"),
        "R: mounted" => Some("R: подключён"),
        "R: not mounted" => Some("R: не подключён"),
        "RAM disk dismounted" => Some("RAM-диск отключён"),
        "RAM-disk log redirection" => Some("Перенаправление журналов на RAM-диск"),
        "RAM-disk log redirection and SQLite log interception" => Some("Перенаправление журналов на RAM-диск и перехват записей SQLite"),
        "Range" => Some("Период"),
        "Ranking" => Some("Рейтинг"),
        "Ranking totals cleared and persisted" => Some("Итоги рейтинга очищены и сохранены"),
        "Read" => Some("Чтение"),
        "Read MB/s" => Some("Чтение, МБ/с"),
        "Read rate" => Some("Скорость чтения"),
        "Read sustain" => Some("Длительность чтения"),
        "Read/write ratio" => Some("Соотношение чтения и записи"),
        "Read/write ratio gate: a read burst only counts as disk scanning once reads reach this multiple of writes, which keeps ordinary mixed traffic from tripping it." => Some("Порог соотношения чтения и записи: всплеск чтения считается сканированием диска, только если скорость чтения достигает указанного множителя скорости записи. Это помогает не считать обычную смешанную нагрузку сканированием."),
        "Recent alerts" => Some("Последние предупреждения"),
        "Redeploy" => Some("Развернуть повторно"),
        "Refresh" => Some("Обновить"),
        "Registers the unelevated ACDF-Tray logon task, started hidden with --tray: only the tray message pump runs until the first Show ACDF click creates the window." => Some("Регистрирует задачу входа ACDF-Tray без повышенных прав. Она запускается скрыто с параметром --tray: сначала работает только обработчик системного трея, а окно создаётся после первого нажатия «Показать ACDF»."),
        "Reload" => Some("Перезагрузить"),
        "Remove" => Some("Удалить"),
        "Removes the logon task and the PATH wrapper" => Some("Удаляет задачу входа и обёртку в PATH"),
        "Removes the logs link" => Some("Удаляет ссылку на журналы"),
        "Removes the logs link, the logon task and the PATH wrapper, and tries to restore the shortcuts." => Some("Удаляет ссылку на журналы, задачу входа и обёртку в PATH, затем пытается восстановить ярлыки."),
        "Requested an elevated monitor start" => Some("Отправлен запрос на запуск монитора с повышенными правами"),
        "Reset failed" => Some("Не удалось сбросить"),
        "Reset totals" => Some("Сбросить итоги"),
        "Revert" => Some("Отменить"),
        "Revert Codex protection" => Some("Отменить защиту Codex"),
        "Revert protection" => Some("Отменить защиту"),
        "Reverted" => Some("Отменено"),
        "Reverting protection…" => Some("Отмена защиты…"),
        "Run a release build first, then save the settings again." => Some("Сначала соберите релизную версию, затем сохраните настройки ещё раз."),
        "Runtime" => Some("Состояние"),
        "Sample period" => Some("Интервал измерения"),
        "Sampling and cooldown" => Some("Интервал измерения и пауза уведомлений"),
        "Save" => Some("Сохранить"),
        "Saved" => Some("Сохранено"),
        "Saving failed" => Some("Не удалось сохранить"),
        "Saving raises one UAC prompt to register the elevated task" => Some("При сохранении появится один запрос UAC для регистрации задачи с повышенными правами"),
        "Saving reconciles two logon tasks for the current user: ACDF-Monitor starts the background daemon, ACDF-Tray starts the tray GUI." => Some("При сохранении настраиваются две задачи входа текущего пользователя: ACDF-Monitor запускает фоновую службу, ACDF-Tray — графический интерфейс в системном трее."),
        "Settings" => Some("Настройки"),
        "Settings saved" => Some("Настройки сохранены"),
        "Show ACDF" => Some("Показать ACDF"),
        "Show the full output" => Some("Показать полный вывод"),
        "Silent mode" => Some("Тихий режим"),
        "Silent mode off" => Some("Тихий режим выключен"),
        "Silent mode on · still measuring, no notifications" => Some("Тихий режим включён · измерения продолжаются, уведомлений нет"),
        "Start service" => Some("Запустить службу"),
        "Start the tray GUI at logon" => Some("Запускать интерфейс в трее при входе в систему"),
        "Startup and rights" => Some("Запуск и права доступа"),
        "Stats flushes" => Some("Сбросы статистики"),
        "Still starting; check again in a few seconds" => Some("Запуск ещё выполняется; проверьте через несколько секунд"),
        "Stop guarding" => Some("Остановить защиту"),
        "Stops the automatic verification and the observer; an installed persistent trigger is not removed." => Some("Останавливает автоматическую проверку и наблюдателя; уже установленный постоянный триггер не удаляется."),
        "Sync" => Some("Синхронизировать"),
        "Test connection" => Some("Проверить соединение"),
        "The GUI executable was not found" => Some("Исполняемый файл графического интерфейса не найден"),
        "The UAC prompt was most likely dismissed. Press Save again and choose Yes." => Some("Вероятно, запрос UAC был закрыт. Нажмите «Сохранить» ещё раз и выберите «Да»."),
        "The allocated size of a database file may not shrink at once; neither file size nor row count alone tells you whether a filesystem write request happened." => Some("Выделенный размер файла базы данных может уменьшиться не сразу. По одному размеру файла или количеству строк нельзя определить, выполнялась ли запись в файловую систему."),
        "The background job exited unexpectedly — try again" => Some("Фоновая задача неожиданно завершилась — попробуйте ещё раз"),
        "The background job exited unexpectedly. Please try again." => Some("Фоновая задача неожиданно завершилась. Попробуйте ещё раз."),
        "The chart keeps the last 180 seconds. The window grows from the first sample and then scrolls left once full, so the time axis is never squeezed." => Some("График хранит последние 180 секунд. Сначала он заполняется от первого измерения, а затем прокручивается влево, поэтому временная шкала не сжимается."),
        "The monitor is already running" => Some("Монитор уже запущен"),
        "The monitor service refused the request" => Some("Служба мониторинга отклонила запрос"),
        "The monitor service refused the status request" => Some("Служба мониторинга отклонила запрос состояния"),
        "The monitor service returned no status" => Some("Служба мониторинга не вернула состояние"),
        "The operation failed" => Some("Операция не выполнена"),
        "The physical-disk total minus every attributed process. Cache write-back, kernel threads and short-lived processes usually land here." => Some("Общий объём физического диска за вычетом операций, отнесённых к процессам. Сюда обычно попадают сброс кэша, потоки ядра и кратковременно работающие процессы."),
        "The previous configuration step is still running" => Some("Предыдущий этап настройки ещё выполняется"),
        "The same kind of alert will not notify again within this window." => Some("Повторное предупреждение того же типа не будет показано в течение этого интервала."),
        "The status query ended unexpectedly" => Some("Запрос состояния неожиданно завершился"),
        "The symlink stays" => Some("Символическая ссылка остаётся"),
        "The threshold has to be exceeded continuously for this many seconds, which filters out momentary spikes." => Some("Порог должен непрерывно превышаться в течение указанного количества секунд. Это отсекает кратковременные всплески."),
        "The whitelist is empty" => Some("Белый список пуст"),
        "The whitelist only suppresses notifications; sampling, charts and ranking are untouched." => Some("Белый список отключает только уведомления; измерения, графики и рейтинг продолжают работать."),
        "These are the logical log rows and bytes Codex builds at application level, evidence that logs really were attempted while the trigger was active. They are not physical writes, NAND writes or erase counts." => Some("Это логические строки и объёмы журналов, формируемые Codex на уровне приложения. Они показывают, что программа пыталась записывать журналы при активном триггере. Это не физические записи, не записи в NAND и не количество циклов стирания."),
        "Thresholds, sampling, startup and ETW rights" => Some("Пороги, измерения, запуск и права ETW"),
        "Ticking this and saving raises one UAC prompt and switches the ACDF-Monitor scheduled task to run with highest privileges; the GUI itself always stays unelevated. With ETW on the GUI only starts that task, so no unelevated daemon can take the global mutex first." => Some("При включении этого параметра и сохранении появится один запрос UAC, после чего задача ACDF-Monitor будет запускаться с максимальными правами. Сам интерфейс всегда работает без повышения прав. При включённом ETW графический интерфейс запускает только эту задачу, поэтому фоновая служба без повышенных прав не сможет первой занять глобальный mutex."),
        "Top readers" => Some("Лидеры по чтению"),
        "Top writers" => Some("Лидеры по записи"),
        "Total read" => Some("Всего прочитано"),
        "Total written" => Some("Всего записано"),
        "Totals for the whole physical disk. Whether they actually raise an alert is decided by the two switches under Alerts on the right." => Some("Итоги по всему физическому диску. Будут ли они вызывать предупреждения, определяется двумя переключателями в разделе «Предупреждения» справа."),
        "Totals live in memory and are written to guardian-stats.json every 10 minutes and on a clean exit." => Some("Итоги хранятся в памяти и записываются в guardian-stats.json каждые 10 минут и при корректном завершении."),
        "Totals since the last reset, attributed per process" => Some("Итоги с момента последнего сброса с разбивкой по процессам"),
        "Trigger installs" => Some("Установки триггера"),
        "Unsaved changes" => Some("Несохранённые изменения"),
        "Uptime" => Some("Время работы"),
        "Use Start service, top right, to begin measuring" => Some("Чтобы начать измерения, нажмите «Запустить службу» в правом верхнем углу"),
        "Version, paths and runtime" => Some("Версия, пути и состояние"),
        "Waiting for a logs database" => Some("Ожидание базы журналов"),
        "Waiting for the daemon to accumulate the selected range" => Some("Ожидание накопления данных за выбранный период фоновой службой"),
        "Waiting for the first two samples" => Some("Ожидание первых двух измерений"),
        "Want the logs back on the SSD?" => Some("Вернуть журналы на SSD?"),
        "What is counted, and diagnostics" => Some("Что учитывается и диагностика"),
        "Whitelist" => Some("Белый список"),
        "Whitelisted processes" => Some("Процессы в белом списке"),
        "Whole-disk read alert" => Some("Предупреждение об общем чтении диска"),
        "Whole-disk thresholds" => Some("Общие пороги диска"),
        "Whole-disk write alert" => Some("Предупреждение об общей записи на диск"),
        "Working in the background; the window stays usable" => Some("Работает в фоновом режиме; окном по-прежнему можно пользоваться"),
        "Working…" => Some("Выполняется…"),
        "Wraps the codex launcher" => Some("Добавляет обёртку к запуску Codex"),
        "Write" => Some("Запись"),
        "Write IOPS" => Some("IOPS записи"),
        "Write MB/s" => Some("Запись, МБ/с"),
        "Write and read alerts raised today. Whitelisted processes and anything suppressed by silent mode are not counted." => Some("Количество предупреждений о записи и чтении за сегодня. Процессы из белого списка и предупреждения, подавленные тихим режимом, не учитываются."),
        "Write bytes" => Some("Объём записи"),
        "Write calls" => Some("Вызовы записи"),
        "Write operations per second on the physical disk. Dense small-file writes push IOPS far above what the throughput suggests." => Some("Количество операций записи на физический диск в секунду. При интенсивной записи множества небольших файлов IOPS может быть намного выше, чем можно предположить по скорости передачи данных."),
        "Write rate" => Some("Скорость записи"),
        "Write sustain" => Some("Длительность записи"),
        "acdf-daemon.exe not found" => Some("acdf-daemon.exe не найден"),
        "and tries to restore the original shortcuts" => Some("и пытается восстановить исходные ярлыки"),
        "applies at once" => Some("применяется сразу"),
        "configured but not running" => Some("настроено, но не запущено"),
        "daemon offline" => Some("фоновая служба недоступна"),
        "daemon online" => Some("фоновая служба работает"),
        "everything on it is lost — a RAM disk is volatile" => Some("всё его содержимое будет потеряно — RAM-диск энергозависим"),
        "guardian not running" => Some("Guardian не запущен"),
        "logs land on the SSD again" => Some("журналы снова записываются на SSD"),
        "off" => Some("выключено"),
        "on" => Some("включено"),
        "ops/s" => Some("операций/с"),
        "physical totals" => Some("физические итоги"),
        "read" => Some("чтение"),
        "read-only · click to copy" => Some("только чтение · нажмите, чтобы скопировать"),
        "reconciled on save" => Some("применяется при сохранении"),
        "so the RAM disk is ready before every start" => Some("чтобы RAM-диск был готов до каждого запуска"),
        "startup chain" => Some("цепочка запуска"),
        "the elevated process returned no valid handle" => Some("процесс с повышенными правами не вернул корректный дескриптор"),
        "the setup script timed out" => Some("время ожидания сценария настройки истекло"),
        "the state, goals and memories databases are untouched" => Some("базы state, goals и memories не затрагиваются"),
        "then creates a ≥256 MB RAM disk, which needs one UAC prompt" => Some("затем создаёт RAM-диск объёмом не менее 256 МБ; потребуется один запрос UAC"),
        "tray autostart off" => Some("автозапуск трея выключен"),
        "trigger verified · waiting for Codex" => Some("триггер проверен · ожидание Codex"),
        "use Revert protection instead of dismounting" => Some("используйте «Отменить защиту», а не отключение тома"),
        "without Revert it dangles until the next Redeploy recreates the volume" => Some("без отмены защиты ссылка останется нерабочей до следующего развертывания тома"),
        "write" => Some("запись"),
        "write / read" => Some("запись / чтение"),
        "tools/exp-write-hook not found · start the GUI from the source tree" => Some("Каталог tools/exp-write-hook не найден · запустите GUI из каталога исходного кода"),
        "No reliable process attribution" => Some("Не удалось надёжно определить процесс-источник"),
        _ => None,
    }
}

fn russian_dynamic(text: String) -> String {
    if let Some(v)=text.strip_prefix("disk write ").and_then(|s|s.strip_suffix(" MB/s")){return format!("Запись диска: {v} МБ/с");}
    if let Some(v)=text.strip_prefix("disk read ").and_then(|s|s.strip_suffix(" MB/s")){return format!("Чтение диска: {v} МБ/с");}
    if let Some((head,seconds))=text.rsplit_once(" · sustained "){if let Some(seconds)=seconds.strip_suffix('s'){return format!("{head} · в течение {seconds} с");}}
    if let Some(rest)=text.strip_prefix("ETW needs one Save on the Settings page plus a UAC prompt ("){return format!("Для включения ETW нажмите «Сохранить» на странице «Настройки» и подтвердите запрос UAC ({rest}");}
    if let Some(rest)=text.strip_prefix("ETW running · "){if let Some(n)=rest.strip_suffix(" events"){return format!("ETW работает · событий: {n}");}}
    if let Some(rest)=text.strip_prefix("Monitor runs elevated · tray autostart "){if let Some((state,count))=rest.split_once(" · "){if let Some(n)=count.strip_suffix(" events received"){return format!("Монитор работает с повышенными правами · автозапуск трея: {state} · получено событий: {n}");}}}
    if let Some(rest)=text.strip_prefix("Tray autostart "){if let Some((state,why))=rest.split_once("; ETW is not ready yet: "){return format!("Автозапуск трея: {state}; ETW ещё не готов: {why}");}}
    if let Some(rest)=text.strip_prefix("ETW is off · monitor runs unelevated · tray autostart "){return format!("ETW выключен · монитор работает без повышенных прав · автозапуск трея: {rest}");}
    if let Some((error,rest))=text.split_once("\n\nCheck that the monitor service is running, and wait for the UAC prompt instead of clicking again.\nFull log: "){return format!("{error}\n\nУбедитесь, что служба мониторинга запущена. Дождитесь окна UAC и не нажимайте кнопку несколько раз.\nПолный журнал: {rest}");}
    if let Some(rest)=text.strip_prefix("Language changed, but saving failed: "){return format!("Язык изменён, но сохранить настройки не удалось: {rest}");}
    if let Some(rest)=text.strip_prefix("Saving failed: "){return format!("Не удалось сохранить настройки: {rest}");}
    if let Some(rest)=text.strip_prefix("Cannot toggle log protection: "){return format!("Не удалось переключить защиту журналов: {rest}");}
    if let Some(rest)=text.strip_suffix("s ago"){if !rest.is_empty()&&rest.chars().all(|c|c.is_ascii_digit()){return format!("{rest} с назад");}}
    if let Some(rest)=text.strip_suffix(" min ago"){if !rest.is_empty()&&rest.chars().all(|c|c.is_ascii_digit()){return format!("{rest} мин. назад");}}
    if let Some(rest)=text.strip_suffix(" h ago"){if !rest.is_empty()&&rest.chars().all(|c|c.is_ascii_digit()){return format!("{rest} ч назад");}}
    if let Some(rest)=text.strip_prefix("running · "){if let Some(n)=rest.strip_suffix(" events"){return format!("работает · событий: {n}");}}
    if let Some(rest)=text.strip_suffix(" min"){if !rest.is_empty()&&rest.chars().all(|c|c.is_ascii_digit()){return format!("{rest} мин.");}}
    if let Some(rest)=text.strip_suffix(" entries"){if !rest.is_empty()&&rest.chars().all(|c|c.is_ascii_digit()){return format!("{rest} записей");}}
    if let Some(rest)=text.strip_prefix("tool "){return format!("инструмент {rest}");}
    if let Some(rest)=text.strip_prefix("Protected · observers "){return format!("Защита включена · наблюдателей {rest}");}
    if let Some(rest)=text.strip_prefix("trigger verified · observers "){return format!("Триггер проверен · наблюдателей {rest}");}
    if let Some(rest)=text.strip_prefix("Cannot open the watcher window: "){return format!("Не удалось открыть окно наблюдения: {rest}");}
    if let Some(rest)=text.strip_prefix("Retired dangerous experiment: "){return format!("Отключённый опасный эксперимент: {rest}");}
    if let Some(rest)=text.strip_prefix("Added "){return format!("Добавлено: {rest}");}
    if let Some(rest)=text.strip_prefix("Removed "){return format!("Удалено: {rest}");}
    if let Some(rest)=text.strip_prefix("Written · last "){return format!("Записано за период: {rest}");}
    if let Some(rest)=text.strip_prefix("Read · last "){return format!("Прочитано за период: {rest}");}
    if let Some(rest)=text.strip_prefix("unattributed "){return format!("Не распределено: {rest}");}
    if let Some(rest)=text.strip_prefix("tray autostart · "){return format!("Автозапуск трея · {rest}");}
    if let Some(rest)=text.strip_prefix("background task "){return format!("Фоновая задача {rest}");}
    if let Some(rest)=text.strip_prefix("start failed: "){return format!("Не удалось запустить: {rest}");}
    if let Some(rest)=text.strip_prefix("cannot invoke the task scheduler: "){return format!("Не удалось вызвать планировщик заданий: {rest}");}
    if let Some(rest)=text.strip_prefix("could not start the "){if let Some(name)=rest.strip_suffix(" scheduled task"){return format!("Не удалось запустить запланированную задачу {name}");}}
    if let Some(rest)=text.strip_prefix("the UAC prompt failed or was cancelled: "){return format!("Запрос UAC завершился ошибкой или был отменён: {rest}");}
    if let Some(rest)=text.strip_prefix("the setup script failed (exit code "){if let Some(code)=rest.strip_suffix(')'){return format!("Сценарий настройки завершился с ошибкой (код: {code})");}}
    if let Some(rest)=text.strip_prefix("cannot read the setup process exit code: "){return format!("Не удалось прочитать код завершения процесса настройки: {rest}");}
    if let Some(rest)=text.strip_prefix("waiting for the setup process failed: "){return format!("Не удалось дождаться завершения процесса настройки: {rest}");}
    if let Some(rest)=text.strip_prefix("cannot start the setup script: "){return format!("Не удалось запустить сценарий настройки: {rest}");}
    if let Some(rest)=text.strip_prefix("waiting for the setup script failed: "){return format!("Не удалось дождаться завершения сценария настройки: {rest}");}
    if let Some((lead,rest))=text.split_once("\nsustained "){if let Some(seconds)=rest.strip_suffix('s'){return format!("{lead}\nДлительность: {seconds} с");}}
    if let Some((lead,rest))=text.split_once(" · sustained "){if let Some((seconds,physical))=rest.split_once("s\nphysical disk "){if let Some(rate)=physical.strip_suffix(" MB/s"){return format!("{lead} · длительность: {seconds} с\nФизический диск: {rate} МБ/с");}}}
    if let Some(rest)=text.strip_prefix("cannot start pwsh: "){return format!("Не удалось запустить pwsh: {rest}");}
    if let Some(rest)=text.strip_prefix("full log: "){return format!("Полный журнал: {rest}");}
    if let Some(rest)=text.strip_prefix("Dismount failed (exit "){if let Some((code,body))=rest.split_once(").\n"){return format!("Не удалось отключить том (код: {code}).\n{body}");}}
    if text.starts_with("No trusted PowerShell found "){return "Не удалось найти доверенную установку PowerShell (проверяются только системные пути; PATH не используется)".to_string();}
    if text.starts_with("codex-logs-ram.ps1 not found "){return "codex-logs-ram.ps1 не найден (запустите из дерева исходников DiskWatch или скопируйте папку tools/)".to_string();}
    if text.starts_with("deploy-codex-protect.ps1 not found "){return "deploy-codex-protect.ps1 не найден (запустите из дерева исходников DiskWatch или скопируйте папку tools/)".to_string();}
    if let Some(rest)=text.strip_prefix("...(earlier output omitted)...\n"){return format!("...(предыдущий вывод пропущен)...\n{rest}");}
    if let Some(rest)=text.strip_prefix("Deploy failed (exit "){if let Some((code,body))=rest.split_once(")\n"){return format!("Развертывание не удалось (код: {code})\n{body}");}}
    if let Some(rest)=text.strip_prefix("ETW-confirmed "){if let Some(culprit)=rest.strip_suffix(" (episode average)"){return format!("Подтверждено ETW: {culprit} (средняя скорость за эпизод)");}}
    if let Some(rest)=text.strip_prefix("ETW-observed sources: "){return format!("Источники, обнаруженные ETW: {rest}");}
    if let Some(rest)=text.strip_prefix("Suspected sources: "){return format!("Предполагаемые источники: {rest}");}
    if let Some(rest)=text.strip_prefix("Found logs: "){if let Some(names)=rest.strip_suffix(" (notification only, nothing is blocked)"){return format!("Обнаружены журналы: {names} (только уведомление, блокировки нет)");}}
    if let Some(rest)=text.strip_prefix("Whitelist "){return format!("Белый список: {rest}");}
    text
}

#[macro_export]
macro_rules! tr {
    ($zh:expr, $en:expr) => {
        match $crate::i18n::lang() {
            $crate::i18n::Lang::Zh => $zh,
            $crate::i18n::Lang::En => $en,
            $crate::i18n::Lang::Ru => $crate::i18n::IntoRussian::into_russian($en),
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_round_trip_and_accept_common_spellings() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_tag(lang.tag()), Some(lang));
        }
        assert_eq!(Lang::from_tag("zh"), Some(Lang::Zh));
        assert_eq!(Lang::from_tag("zh-Hans-CN"), Some(Lang::Zh));
        assert_eq!(Lang::from_tag("EN-GB"), Some(Lang::En));
        assert_eq!(Lang::from_tag("ru-RU"), Some(Lang::Ru));
        assert_eq!(Lang::from_tag("RUSSIAN"), Some(Lang::Ru));
        assert_eq!(Lang::from_tag("de"), None);
    }

    #[test]
    fn json_uses_stable_tags_and_accepts_aliases() {
        assert_eq!(serde_json::to_string(&Lang::Zh).unwrap(), "\"zh-CN\"");
        assert_eq!(serde_json::to_string(&Lang::En).unwrap(), "\"en\"");
        assert_eq!(serde_json::to_string(&Lang::Ru).unwrap(), "\"ru\"");
        assert_eq!(serde_json::from_str::<Lang>("\"en-US\"").unwrap(), Lang::En);
        assert_eq!(serde_json::from_str::<Lang>("\"ru-RU\"").unwrap(), Lang::Ru);
        assert_eq!(serde_json::from_str::<Lang>("\"zh\"").unwrap(), Lang::Zh);
    }

    #[test]
    fn default_is_chinese() {
        assert_eq!(Lang::default(), Lang::Zh);
        assert_eq!(Lang::from_index(usize::MAX), Lang::Zh);
        assert_eq!(Lang::from_index(2), Lang::Ru);
    }

    #[test]
    fn russian_language_is_available_and_translates_common_ui_strings() {
        assert_eq!(Lang::Ru.native_name(), "Русский");
        let rendered = with_lang(Lang::Ru, || crate::tr!("中文", "Language"));
        assert_eq!(rendered, "Язык");
    }

    #[test]
    fn russian_dynamic_strings_are_translated() {
        let rendered = with_lang(Lang::Ru, || {
            crate::tr!("写盘".to_string(), format!("disk write {:.1} MB/s", 4.2))
        });
        assert_eq!(rendered, "Запись диска: 4.2 МБ/с");
    }

    #[test]
    fn with_lang_restores_the_previous_language() {
        let before = lang();
        let rendered = with_lang(Lang::En, || crate::tr!("中文", "English"));
        assert_eq!(rendered, "English");
        assert_eq!(lang(), before);
    }

    #[test]
    fn with_lang_restores_the_previous_language_after_a_panic() {
        let before = lang();
        let panicked = std::panic::catch_unwind(|| {
            with_lang(Lang::En, || panic!("render failed"));
        });
        assert!(panicked.is_err());
        assert_eq!(lang(), before);
    }
}
