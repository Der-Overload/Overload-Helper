use crate::tweaks::debloat::{AppxPackageStatus, AppxScope};
use crate::tweaks::drivers::{DriverDate, DriverSource, Failure, RestoreIssue};
use crate::tweaks::runtimes::{ComponentId, ComponentState};
use crate::tweaks::{ActionId, Category, PresetKind, RiskLevel, TweakId, TweakStatus};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    PtBr,
    En,
    Es,
    De,
    Ru,
    Zh,
}

impl Default for Language {
    fn default() -> Self {
        Self::PtBr
    }
}

impl Language {
    pub fn all() -> &'static [Language] {
        &[
            Language::PtBr,
            Language::En,
            Language::Es,
            Language::De,
            Language::Ru,
            Language::Zh,
        ]
    }

    pub fn native_name(&self) -> &'static str {
        match self {
            Language::PtBr => "Português (BR)",
            Language::En => "English",
            Language::Es => "Español",
            Language::De => "Deutsch",
            Language::Ru => "Русский",
            Language::Zh => "简体中文",
        }
    }
}

pub struct Strings {
    pub lang: Language,
}

impl Strings {
    pub fn new(lang: Language) -> Self {
        Self { lang }
    }

    pub fn profile_no_changes(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Nenhuma mudança a aplicar",
            Language::En => "No changes to apply",
            Language::Es => "No hay cambios para aplicar",
            Language::De => "Keine Änderungen anzuwenden",
            Language::Ru => "Нет изменений для применения",
            Language::Zh => "没有需要应用的更改",
        }
    }

    pub fn profile_review_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Revisar alterações",
            Language::En => "Review changes",
            Language::Es => "Revisar cambios",
            Language::De => "Änderungen prüfen",
            Language::Ru => "Проверить изменения",
            Language::Zh => "检查更改",
        }
    }

    pub fn profile_review_body(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Confira as mudanças que serão aplicadas neste PC.",
            Language::En => "Review the changes that will be applied on this PC.",
            Language::Es => "Revisa los cambios que se aplicarán en este PC.",
            Language::De => "Prüfen Sie die Änderungen, die auf diesem PC angewendet werden.",
            Language::Ru => "Проверьте изменения, которые будут применены на этом ПК.",
            Language::Zh => "请检查将在这台电脑上应用的更改。",
        }
    }

    pub fn profile_enable_label(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Ativar",
            Language::En => "Enable",
            Language::Es => "Activar",
            Language::De => "Aktivieren",
            Language::Ru => "Включить",
            Language::Zh => "启用",
        }
    }

    pub fn bloat_report_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Resultado da remoção",
            Language::En => "Removal results",
            Language::Es => "Resultado de la eliminación",
            Language::De => "Ergebnis der Deinstallation",
            Language::Ru => "Результаты удаления",
            Language::Zh => "卸载结果",
        }
    }

    pub fn bloat_scope_current(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Somente a conta atual",
            Language::En => "Current account only",
            Language::Es => "Solo la cuenta actual",
            Language::De => "Nur das aktuelle Konto",
            Language::Ru => "Только текущая учётная запись",
            Language::Zh => "仅当前账户",
        }
    }

    pub fn bloat_scope_all(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Todas as contas deste PC",
            Language::En => "All accounts on this PC",
            Language::Es => "Todas las cuentas de este PC",
            Language::De => "Alle Konten auf diesem PC",
            Language::Ru => "Все учётные записи этого ПК",
            Language::Zh => "此电脑上的所有账户",
        }
    }

    pub fn bloat_scope_future(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Remover também dos novos perfis",
            Language::En => "Also remove from new profiles",
            Language::Es => "Quitar también de perfiles nuevos",
            Language::De => "Auch aus neuen Profilen entfernen",
            Language::Ru => "Удалить также из новых профилей",
            Language::Zh => "也从新配置文件中移除",
        }
    }

    pub fn appx_outcome_label(&self, status: AppxPackageStatus) -> &'static str {
        match (self.lang, status) {
            (Language::PtBr, AppxPackageStatus::Removed) => "Removido",
            (Language::En, AppxPackageStatus::Removed) => "Removed",
            (Language::Es, AppxPackageStatus::Removed) => "Eliminado",
            (Language::De, AppxPackageStatus::Removed) => "Entfernt",
            (Language::Ru, AppxPackageStatus::Removed) => "Удалено",
            (Language::Zh, AppxPackageStatus::Removed) => "已移除",
            (Language::PtBr, AppxPackageStatus::PartiallyRemoved) => "Remoção parcial",
            (Language::En, AppxPackageStatus::PartiallyRemoved) => "Partly removed",
            (Language::Es, AppxPackageStatus::PartiallyRemoved) => "Eliminación parcial",
            (Language::De, AppxPackageStatus::PartiallyRemoved) => "Teilweise entfernt",
            (Language::Ru, AppxPackageStatus::PartiallyRemoved) => "Удалено частично",
            (Language::Zh, AppxPackageStatus::PartiallyRemoved) => "部分移除",
            (Language::PtBr, AppxPackageStatus::NotInstalled) => "Já estava ausente",
            (Language::En, AppxPackageStatus::NotInstalled) => "Already absent",
            (Language::Es, AppxPackageStatus::NotInstalled) => "Ya estaba ausente",
            (Language::De, AppxPackageStatus::NotInstalled) => "Bereits nicht vorhanden",
            (Language::Ru, AppxPackageStatus::NotInstalled) => "Уже отсутствовало",
            (Language::Zh, AppxPackageStatus::NotInstalled) => "原本不存在",
            (Language::PtBr, AppxPackageStatus::Protected) => "Protegido",
            (Language::En, AppxPackageStatus::Protected) => "Protected",
            (Language::Es, AppxPackageStatus::Protected) => "Protegido",
            (Language::De, AppxPackageStatus::Protected) => "Geschützt",
            (Language::Ru, AppxPackageStatus::Protected) => "Защищено",
            (Language::Zh, AppxPackageStatus::Protected) => "受保护",
            (Language::PtBr, AppxPackageStatus::InvalidId) => "Pacote inválido",
            (Language::En, AppxPackageStatus::InvalidId) => "Invalid package",
            (Language::Es, AppxPackageStatus::InvalidId) => "Paquete no válido",
            (Language::De, AppxPackageStatus::InvalidId) => "Ungültiges Paket",
            (Language::Ru, AppxPackageStatus::InvalidId) => "Некорректный пакет",
            (Language::Zh, AppxPackageStatus::InvalidId) => "无效软件包",
            (Language::PtBr, AppxPackageStatus::Failed) => "Falhou",
            (Language::En, AppxPackageStatus::Failed) => "Failed",
            (Language::Es, AppxPackageStatus::Failed) => "Falló",
            (Language::De, AppxPackageStatus::Failed) => "Fehlgeschlagen",
            (Language::Ru, AppxPackageStatus::Failed) => "Ошибка",
            (Language::Zh, AppxPackageStatus::Failed) => "失败",
        }
    }

    pub fn bloat_scope_warning(&self, scope: AppxScope, deprovision: bool) -> String {
        let account = match scope {
            AppxScope::CurrentUser => self.bloat_scope_current(),
            AppxScope::AllUsers => self.bloat_scope_all(),
        };
        let warning = match self.lang {
            Language::PtBr => "A remoção pode apagar dados locais dos aplicativos.",
            Language::En => "Removal may delete local app data.",
            Language::Es => "La eliminación puede borrar datos locales.",
            Language::De => "Lokale App-Daten können gelöscht werden.",
            Language::Ru => "Локальные данные приложений могут быть удалены.",
            Language::Zh => "这可能会删除应用的本地数据。",
        };
        if deprovision {
            format!("{account}
{}
{warning}", self.bloat_scope_future())
        } else {
            format!("{account}
{warning}")
        }
    }

    pub fn copilot_remove_warning(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "O Copilot será removido das contas deste PC. Restaurar as políticas libera uma reinstalação pela Store.",
            Language::En => "Copilot will be removed from accounts on this PC. Restoring policies lets you reinstall it from the Store.",
            Language::Es => "Copilot se quitará de las cuentas de este PC. Al restaurar las políticas podrás reinstalarlo desde la Store.",
            Language::De => "Copilot wird für die Konten auf diesem PC entfernt. Nach dem Wiederherstellen der Richtlinien können Sie ihn aus dem Store neu installieren.",
            Language::Ru => "Copilot будет удалён из учётных записей этого ПК. После восстановления политик его можно установить из Store.",
            Language::Zh => "将从此电脑的账户中移除 Copilot。恢复策略后，可以从商店重新安装。",
        }
    }

    pub fn recall_remove_warning(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Desativar o Recall pode apagar os instantâneos que ele já salvou.",
            Language::En => "Disabling Recall may delete snapshots it already saved.",
            Language::Es => "Desactivar Recall puede borrar las instantáneas guardadas.",
            Language::De => "Das Deaktivieren von Recall kann gespeicherte Momentaufnahmen löschen.",
            Language::Ru => "Отключение Recall может удалить сохранённые снимки.",
            Language::Zh => "关闭 Recall 可能会删除已保存的快照。",
        }
    }

    pub fn tweak_status_label(&self, status: TweakStatus) -> &'static str {
        match (self.lang, status) {
            (Language::PtBr, TweakStatus::On) => "Aplicado",
            (Language::En, TweakStatus::On) => "Applied",
            (Language::Es, TweakStatus::On) => "Aplicado",
            (Language::De, TweakStatus::On) => "Angewendet",
            (Language::Ru, TweakStatus::On) => "Применено",
            (Language::Zh, TweakStatus::On) => "已应用",
            (Language::PtBr, TweakStatus::Off) => "Desativado",
            (Language::En, TweakStatus::Off) => "Off",
            (Language::Es, TweakStatus::Off) => "Desactivado",
            (Language::De, TweakStatus::Off) => "Aus",
            (Language::Ru, TweakStatus::Off) => "Отключено",
            (Language::Zh, TweakStatus::Off) => "关闭",
            (Language::PtBr, TweakStatus::Partial) => "Aplicado parcialmente",
            (Language::En, TweakStatus::Partial) => "Partially applied",
            (Language::Es, TweakStatus::Partial) => "Aplicado en parte",
            (Language::De, TweakStatus::Partial) => "Teilweise angewendet",
            (Language::Ru, TweakStatus::Partial) => "Применено частично",
            (Language::Zh, TweakStatus::Partial) => "部分应用",
            (Language::PtBr, TweakStatus::Absent) => "Ausente",
            (Language::En, TweakStatus::Absent) => "Absent",
            (Language::Es, TweakStatus::Absent) => "Ausente",
            (Language::De, TweakStatus::Absent) => "Nicht vorhanden",
            (Language::Ru, TweakStatus::Absent) => "Отсутствует",
            (Language::Zh, TweakStatus::Absent) => "不存在",
            (Language::PtBr, TweakStatus::Unavailable) => "Indisponível neste Windows",
            (Language::En, TweakStatus::Unavailable) => "Unavailable on this Windows version",
            (Language::Es, TweakStatus::Unavailable) => "No disponible en este Windows",
            (Language::De, TweakStatus::Unavailable) => "In dieser Windows-Version nicht verfügbar",
            (Language::Ru, TweakStatus::Unavailable) => "Недоступно в этой версии Windows",
            (Language::Zh, TweakStatus::Unavailable) => "此 Windows 版本不可用",
            (Language::PtBr, TweakStatus::Unverified) => "Não verificado",
            (Language::En, TweakStatus::Unverified) => "Unverified",
            (Language::Es, TweakStatus::Unverified) => "Sin verificar",
            (Language::De, TweakStatus::Unverified) => "Ungeprüft",
            (Language::Ru, TweakStatus::Unverified) => "Не проверено",
            (Language::Zh, TweakStatus::Unverified) => "未验证",
            (Language::PtBr, TweakStatus::RestartNeeded) => "Reinício pendente",
            (Language::En, TweakStatus::RestartNeeded) => "Restart pending",
            (Language::Es, TweakStatus::RestartNeeded) => "Reinicio pendiente",
            (Language::De, TweakStatus::RestartNeeded) => "Neustart ausstehend",
            (Language::Ru, TweakStatus::RestartNeeded) => "Требуется перезагрузка",
            (Language::Zh, TweakStatus::RestartNeeded) => "等待重启",
        }
    }

    pub fn apps_installed_tab(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Instalados",
            Language::En => "Installed",
            Language::Es => "Instaladas",
            Language::De => "Installiert",
            Language::Ru => "Установленные",
            Language::Zh => "已安装",
        }
    }

    pub fn apps_startup_tab(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Inicialização",
            Language::En => "Startup",
            Language::Es => "Inicio",
            Language::De => "Autostart",
            Language::Ru => "Автозагрузка",
            Language::Zh => "启动项",
        }
    }

    pub fn apps_factory_tab(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Faxina de fábrica",
            Language::En => "Factory cleanup",
            Language::Es => "Limpieza de fábrica",
            Language::De => "Vorinstallierte Apps",
            Language::Ru => "Очистка заводских приложений",
            Language::Zh => "清理预装应用",
        }
    }

    pub fn startup_empty(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Nenhuma entrada encontrada",
            Language::En => "No entries found",
            Language::Es => "No se encontraron entradas",
            Language::De => "Keine Einträge gefunden",
            Language::Ru => "Записи не найдены",
            Language::Zh => "未找到启动项",
        }
    }

    pub fn startup_hint(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Controle os programas que iniciam junto com o Windows.",
            Language::En => "Control which programs start with Windows.",
            Language::Es => "Controla qué programas se inician con Windows.",
            Language::De => "Legen Sie fest, welche Programme mit Windows starten.",
            Language::Ru => "Управляйте программами, которые запускаются вместе с Windows.",
            Language::Zh => "管理随 Windows 启动的程序。",
        }
    }

    pub fn startup_scan_failed(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Falha ao verificar a inicialização",
            Language::En => "Could not scan startup entries",
            Language::Es => "No se pudieron revisar las entradas de inicio",
            Language::De => "Autostarteinträge konnten nicht gelesen werden",
            Language::Ru => "Не удалось проверить автозагрузку",
            Language::Zh => "无法扫描启动项",
        }
    }

    pub fn startup_conflict(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Entrada duplicada",
            Language::En => "Duplicate entry",
            Language::Es => "Entrada duplicada",
            Language::De => "Doppelter Eintrag",
            Language::Ru => "Дубликат записи",
            Language::Zh => "重复启动项",
        }
    }

    pub fn startup_windows_disabled(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Desativado no Windows",
            Language::En => "Disabled in Windows",
            Language::Es => "Desactivado en Windows",
            Language::De => "In Windows deaktiviert",
            Language::Ru => "Отключено в Windows",
            Language::Zh => "已在 Windows 中禁用",
        }
    }

    pub fn factory_hint(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Selecione os apps que deseja remover. Por padrão, a remoção vale só para sua conta.",
            Language::En => "Select the apps to remove. Removal applies to your account by default.",
            Language::Es => "Selecciona las apps que deseas eliminar. De forma predeterminada, solo se eliminan de tu cuenta.",
            Language::De => "Wählen Sie die Apps zum Entfernen aus. Standardmäßig gilt dies nur für Ihr Konto.",
            Language::Ru => "Выберите приложения для удаления. По умолчанию они удаляются только из вашей учётной записи.",
            Language::Zh => "选择要移除的应用。默认只从当前帐户移除。",
        }
    }

    pub fn factory_provisioned(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Para novos perfis",
            Language::En => "For new profiles",
            Language::Es => "Para perfiles nuevos",
            Language::De => "Für neue Profile",
            Language::Ru => "Для новых профилей",
            Language::Zh => "适用于新用户",
        }
    }

    pub fn factory_manufacturer_apps(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Apps do fabricante e versões de avaliação",
            Language::En => "Manufacturer apps and trials",
            Language::Es => "Apps del fabricante y versiones de prueba",
            Language::De => "Hersteller-Apps und Testversionen",
            Language::Ru => "Приложения производителя и пробные версии",
            Language::Zh => "厂商应用和试用版",
        }
    }

    pub fn startup_location(&self, machine: bool, folder: bool) -> &'static str {
        match (self.lang, machine, folder) {
            (Language::PtBr, false, true) => "Pasta pessoal",
            (Language::PtBr, true, true) => "Pasta compartilhada",
            (Language::PtBr, false, false) => "Registro pessoal",
            (Language::PtBr, true, false) => "Registro do PC",
            (Language::En, false, true) => "Personal folder",
            (Language::En, true, true) => "Shared folder",
            (Language::En, false, false) => "Personal registry",
            (Language::En, true, false) => "PC registry",
            (Language::Es, false, true) => "Carpeta personal",
            (Language::Es, true, true) => "Carpeta compartida",
            (Language::Es, false, false) => "Registro personal",
            (Language::Es, true, false) => "Registro del PC",
            (Language::De, false, true) => "Persönlicher Ordner",
            (Language::De, true, true) => "Gemeinsamer Ordner",
            (Language::De, false, false) => "Benutzerregistrierung",
            (Language::De, true, false) => "Systemregistrierung",
            (Language::Ru, false, true) => "Личная папка",
            (Language::Ru, true, true) => "Общая папка",
            (Language::Ru, false, false) => "Реестр пользователя",
            (Language::Ru, true, false) => "Системный реестр",
            (Language::Zh, false, true) => "个人文件夹",
            (Language::Zh, true, true) => "共享文件夹",
            (Language::Zh, false, false) => "个人注册表",
            (Language::Zh, true, false) => "系统注册表",
        }
    }

    pub fn factory_remove_selected(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr => format!("Remover ({count})"),
            Language::En => format!("Remove ({count})"),
            Language::Es => format!("Eliminar ({count})"),
            Language::De => format!("Entfernen ({count})"),
            Language::Ru => format!("Удалить ({count})"),
            Language::Zh => format!("移除（{count}）"),
        }
    }

    pub fn factory_returned(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Voltou",
            Language::En => "Reappeared",
            Language::Es => "Ha vuelto",
            Language::De => "Wieder vorhanden",
            Language::Ru => "Вернулось",
            Language::Zh => "已重新出现",
        }
    }

    pub fn factory_history(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Histórico de remoções",
            Language::En => "Removal history",
            Language::Es => "Historial de eliminaciones",
            Language::De => "Entfernungsverlauf",
            Language::Ru => "История удаления",
            Language::Zh => "卸载记录",
        }
    }

    pub fn factory_open_store(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Abrir na Store",
            Language::En => "Open in Store",
            Language::Es => "Abrir en la Store",
            Language::De => "Im Store öffnen",
            Language::Ru => "Открыть в Store",
            Language::Zh => "在商店中打开",
        }
    }

    pub fn group_system(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Sistema",
            Language::En => "System",
            Language::Es => "Sistema",
            Language::De => "System",
            Language::Ru => "Система",
            Language::Zh => "系统",
        }
    }

    pub fn group_tuning(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Otimização",
            Language::En => "Optimization",
            Language::Es => "Optimización",
            Language::De => "Optimierung",
            Language::Ru => "Оптимизация",
            Language::Zh => "优化",
        }
    }

    pub fn category_name(&self, cat: Category) -> &'static str {
        match (self.lang, cat) {
            (Language::PtBr, Category::Overview) => "Início",
            (Language::PtBr, Category::AiCopilot) => "IA e Copilot",
            (Language::PtBr, Category::WindowsUpdate) => "Windows Update",
            (Language::PtBr, Category::Privacy) => "Privacidade",
            (Language::PtBr, Category::DebloatUi) => "Apps e visual",
            (Language::PtBr, Category::Performance) => "Desempenho",
            (Language::PtBr, Category::Maintenance) => "Limpeza",
            (Language::PtBr, Category::Network) => "Rede",
            (Language::PtBr, Category::Apps) => "Aplicativos",
            (Language::PtBr, Category::Drivers) => "Drivers",

            (Language::En, Category::Overview) => "Home",
            (Language::En, Category::AiCopilot) => "AI and Copilot",
            (Language::En, Category::WindowsUpdate) => "Windows Update",
            (Language::En, Category::Privacy) => "Privacy",
            (Language::En, Category::DebloatUi) => "Apps and interface",
            (Language::En, Category::Performance) => "Performance",
            (Language::En, Category::Maintenance) => "Cleanup",
            (Language::En, Category::Network) => "Network",
            (Language::En, Category::Apps) => "Installed apps",
            (Language::En, Category::Drivers) => "Drivers",

            (Language::Es, Category::Overview) => "Inicio",
            (Language::Es, Category::AiCopilot) => "IA y Copilot",
            (Language::Es, Category::WindowsUpdate) => "Windows Update",
            (Language::Es, Category::Privacy) => "Privacidad",
            (Language::Es, Category::DebloatUi) => "Apps y apariencia",
            (Language::Es, Category::Performance) => "Rendimiento",
            (Language::Es, Category::Maintenance) => "Limpieza",
            (Language::Es, Category::Network) => "Red",
            (Language::Es, Category::Apps) => "Aplicaciones",
            (Language::Es, Category::Drivers) => "Controladores",

            (Language::De, Category::Overview) => "Start",
            (Language::De, Category::AiCopilot) => "KI und Copilot",
            (Language::De, Category::WindowsUpdate) => "Windows Update",
            (Language::De, Category::Privacy) => "Datenschutz",
            (Language::De, Category::DebloatUi) => "Apps und Oberfläche",
            (Language::De, Category::Performance) => "Leistung",
            (Language::De, Category::Maintenance) => "Bereinigung",
            (Language::De, Category::Network) => "Netzwerk",
            (Language::De, Category::Apps) => "Installierte Apps",
            (Language::De, Category::Drivers) => "Treiber",

            (Language::Ru, Category::Overview) => "Главная",
            (Language::Ru, Category::AiCopilot) => "ИИ и Copilot",
            (Language::Ru, Category::WindowsUpdate) => "Обновления",
            (Language::Ru, Category::Privacy) => "Приватность",
            (Language::Ru, Category::DebloatUi) => "Приложения и вид",
            (Language::Ru, Category::Performance) => "Производительность",
            (Language::Ru, Category::Maintenance) => "Очистка",
            (Language::Ru, Category::Network) => "Сеть",
            (Language::Ru, Category::Apps) => "Все приложения",
            (Language::Ru, Category::Drivers) => "Драйверы",

            (Language::Zh, Category::Overview) => "主页",
            (Language::Zh, Category::AiCopilot) => "AI 与 Copilot",
            (Language::Zh, Category::WindowsUpdate) => "Windows 更新",
            (Language::Zh, Category::Privacy) => "隐私",
            (Language::Zh, Category::DebloatUi) => "应用与界面",
            (Language::Zh, Category::Performance) => "性能",
            (Language::Zh, Category::Maintenance) => "清理",
            (Language::Zh, Category::Network) => "网络",
            (Language::Zh, Category::Apps) => "已安装应用",
            (Language::Zh, Category::Drivers) => "驱动程序",
        }
    }

    pub fn hero_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Deixe seu Windows mais leve",
            Language::En => "Make Windows lighter",
            Language::Es => "Haz tu Windows más ligero",
            Language::De => "Machen Sie Windows schlanker",
            Language::Ru => "Сделайте Windows легче",
            Language::Zh => "让 Windows 更轻快",
        }
    }

    pub fn hero_subtitle(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Use um perfil pronto ou ajuste cada opção",
            Language::En => "Use a preset or adjust each option",
            Language::Es => "Usa un perfil o ajusta cada opción",
            Language::De => "Nutzen Sie ein Profil oder passen Sie jede Option an",
            Language::Ru => "Выберите профиль или настройте каждую опцию",
            Language::Zh => "选择预设，或逐项调整",
        }
    }

    pub fn preset_name(&self, preset: PresetKind) -> &'static str {
        match (self.lang, preset) {
            (Language::PtBr, PresetKind::EssentialSafe) => "Essencial",
            (Language::PtBr, PresetKind::LowEndPc) => "Leveza máxima",
            (Language::PtBr, PresetKind::Gamer) => "Jogos",

            (Language::En, PresetKind::EssentialSafe) => "Essentials",
            (Language::En, PresetKind::LowEndPc) => "Ultra light",
            (Language::En, PresetKind::Gamer) => "Gaming",

            (Language::Es, PresetKind::EssentialSafe) => "Esencial",
            (Language::Es, PresetKind::LowEndPc) => "Máxima ligereza",
            (Language::Es, PresetKind::Gamer) => "Juegos",

            (Language::De, PresetKind::EssentialSafe) => "Essenziell",
            (Language::De, PresetKind::LowEndPc) => "Maximal leicht",
            (Language::De, PresetKind::Gamer) => "Spiele",

            (Language::Ru, PresetKind::EssentialSafe) => "Базовый",
            (Language::Ru, PresetKind::LowEndPc) => "Облегчённый",
            (Language::Ru, PresetKind::Gamer) => "Игры",

            (Language::Zh, PresetKind::EssentialSafe) => "基础",
            (Language::Zh, PresetKind::LowEndPc) => "极致轻量",
            (Language::Zh, PresetKind::Gamer) => "游戏",
        }
    }

    pub fn preset_desc(&self, preset: PresetKind) -> &'static str {
        match (self.lang, preset) {
            (Language::PtBr, PresetKind::EssentialSafe) => "Tira o Copilot e os anúncios. Seguro em qualquer PC.",
            (Language::PtBr, PresetKind::LowEndPc) => "Desliga o que pesa em segundo plano. Ideal para PC fraco.",
            (Language::PtBr, PresetKind::Gamer) => "Ativa o Modo de Jogo e o plano Desempenho Máximo",

            (Language::En, PresetKind::EssentialSafe) => "Removes Copilot and ads. Safe on any PC.",
            (Language::En, PresetKind::LowEndPc) => "Turns off heavy background tasks. Ideal for older PCs.",
            (Language::En, PresetKind::Gamer) => "Turns on Game Mode and the Ultimate Performance plan",

            (Language::Es, PresetKind::EssentialSafe) => "Quita Copilot y los anuncios. Seguro en cualquier PC.",
            (Language::Es, PresetKind::LowEndPc) => "Apaga lo que pesa en segundo plano. Ideal para PC lentos.",
            (Language::Es, PresetKind::Gamer) => "Activa el Modo de juego y el plan Máximo rendimiento",

            (Language::De, PresetKind::EssentialSafe) => "Entfernt Copilot und Werbung. Sicher auf jedem PC.",
            (Language::De, PresetKind::LowEndPc) => "Schaltet aufwendige Hintergrundprozesse ab. Ideal für ältere PCs.",
            (Language::De, PresetKind::Gamer) => "Aktiviert den Spielmodus und den Energiesparplan Ultimative Leistung",

            (Language::Ru, PresetKind::EssentialSafe) => "Убирает Copilot и рекламу. Безопасно для любого ПК.",
            (Language::Ru, PresetKind::LowEndPc) => "Отключает тяжёлые фоновые процессы. Для слабых ПК.",
            (Language::Ru, PresetKind::Gamer) => "Включает игровой режим и схему «Максимальная производительность»",

            (Language::Zh, PresetKind::EssentialSafe) => "移除 Copilot 和广告，放心使用",
            (Language::Zh, PresetKind::LowEndPc) => "关闭后台耗资源的项目，适合配置较低的电脑",
            (Language::Zh, PresetKind::Gamer) => "开启游戏模式和卓越性能电源计划",
        }
    }

    pub fn tweak_title(&self, id: TweakId) -> &'static str {
        match (self.lang, id) {
            (Language::PtBr, TweakId::DisableSetupPrompts) => "Silenciar avisos de configuração",
            (Language::En, TweakId::DisableSetupPrompts) => "Hide Windows setup prompts",
            (Language::Es, TweakId::DisableSetupPrompts) => "Ocultar avisos de configuración",
            (Language::De, TweakId::DisableSetupPrompts) => "Windows-Einrichtungshinweise ausblenden",
            (Language::Ru, TweakId::DisableSetupPrompts) => "Скрыть напоминания о настройке",
            (Language::Zh, TweakId::DisableSetupPrompts) => "隐藏 Windows 设置提示",
            (Language::PtBr, TweakId::ShowFileExtensions) => "Mostrar extensões de arquivo",
            (Language::En, TweakId::ShowFileExtensions) => "Show file extensions",
            (Language::Es, TweakId::ShowFileExtensions) => "Mostrar extensiones de archivo",
            (Language::De, TweakId::ShowFileExtensions) => "Dateierweiterungen anzeigen",
            (Language::Ru, TweakId::ShowFileExtensions) => "Показывать расширения файлов",
            (Language::Zh, TweakId::ShowFileExtensions) => "显示文件扩展名",
            (Language::PtBr, TweakId::ExplorerThisPc) => "Abrir o Explorador em Este Computador",
            (Language::En, TweakId::ExplorerThisPc) => "Open File Explorer to This PC",
            (Language::Es, TweakId::ExplorerThisPc) => "Abrir el Explorador en Este equipo",
            (Language::De, TweakId::ExplorerThisPc) => "Explorer mit Dieser PC öffnen",
            (Language::Ru, TweakId::ExplorerThisPc) => "Открывать Проводник в разделе Этот компьютер",
            (Language::Zh, TweakId::ExplorerThisPc) => "文件资源管理器打开此电脑",
            (Language::PtBr, TweakId::TaskbarEndTask) => "Finalizar tarefa pela barra de tarefas",
            (Language::En, TweakId::TaskbarEndTask) => "End task from the taskbar",
            (Language::Es, TweakId::TaskbarEndTask) => "Finalizar tareas desde la barra de tareas",
            (Language::De, TweakId::TaskbarEndTask) => "Task über die Taskleiste beenden",
            (Language::Ru, TweakId::TaskbarEndTask) => "Завершать задачи с панели задач",
            (Language::Zh, TweakId::TaskbarEndTask) => "从任务栏结束任务",
            (Language::PtBr, TweakId::CleanEdge) => "Reduzir sugestões no Edge",
            (Language::En, TweakId::CleanEdge) => "Reduce suggestions in Edge",
            (Language::Es, TweakId::CleanEdge) => "Reducir sugerencias en Edge",
            (Language::De, TweakId::CleanEdge) => "Weniger Empfehlungen in Edge",
            (Language::Ru, TweakId::CleanEdge) => "Сократить рекомендации в Edge",
            (Language::Zh, TweakId::CleanEdge) => "减少 Edge 中的推荐",
            (Language::PtBr, TweakId::ExcludeUpdateDrivers) => "Excluir drivers das atualizações",
            (Language::En, TweakId::ExcludeUpdateDrivers) => "Exclude drivers from Windows updates",
            (Language::Es, TweakId::ExcludeUpdateDrivers) => "Excluir controladores de las actualizaciones",
            (Language::De, TweakId::ExcludeUpdateDrivers) => "Treiber aus Windows-Updates ausschließen",
            (Language::Ru, TweakId::ExcludeUpdateDrivers) => "Исключить драйверы из обновлений Windows",
            (Language::Zh, TweakId::ExcludeUpdateDrivers) => "Windows 更新不包含驱动程序",
            (Language::PtBr, TweakId::DeferFeatureUpdates) => "Adiar novas versões por 90 dias",
            (Language::En, TweakId::DeferFeatureUpdates) => "Defer feature updates for 90 days",
            (Language::Es, TweakId::DeferFeatureUpdates) => "Aplazar nuevas versiones 90 días",
            (Language::De, TweakId::DeferFeatureUpdates) => "Funktionsupdates um 90 Tage verschieben",
            (Language::Ru, TweakId::DeferFeatureUpdates) => "Отложить обновления компонентов на 90 дней",
            (Language::Zh, TweakId::DeferFeatureUpdates) => "功能更新推迟 90 天",
            (Language::PtBr, TweakId::RemoveCopilot) => "Remover Copilot",
            (Language::PtBr, TweakId::DisableRecall) => "Desativar Recall",
            (Language::PtBr, TweakId::DisableClickToDo) => "Desativar Click to Do",
            (Language::PtBr, TweakId::DisableEdgeCopilot) => "Tirar Copilot do Edge",
            (Language::PtBr, TweakId::UpdatesSafePause) => "Pausar atualizações automáticas",
            (Language::PtBr, TweakId::UpdatesFullBlock) => "Bloquear o Windows Update",
            (Language::PtBr, TweakId::DisableTelemetry) => "Desativar telemetria",
            (Language::PtBr, TweakId::DisableAdvertisingId) => "Desativar ID de publicidade",
            (Language::PtBr, TweakId::DisableActivityHistory) => "Desativar histórico de atividades",
            (Language::PtBr, TweakId::DisableFeedback) => "Desativar pedidos de comentários",
            (Language::PtBr, TweakId::DisableTelemetryTasks) => "Desativar tarefas de diagnóstico",
            (Language::PtBr, TweakId::DisableWidgets) => "Desativar widgets",
            (Language::PtBr, TweakId::DisableStartBingSearch) => "Tirar o Bing do menu Iniciar",
            (Language::PtBr, TweakId::ClassicContextMenu) => "Menu de clique direito clássico",
            (Language::PtBr, TweakId::DisableAdsAndSuggestions) => "Remover anúncios e sugestões",
            (Language::PtBr, TweakId::DisableEdgeBackground) => "Parar o Edge em segundo plano",
            (Language::PtBr, TweakId::RemoveOneDrive) => "Remover OneDrive",
            (Language::PtBr, TweakId::UltimatePerformancePlan) => "Plano Desempenho Máximo",
            (Language::PtBr, TweakId::EnableGameMode) => "Modo de Jogo",
            (Language::PtBr, TweakId::DisableHibernation) => "Desativar hibernação",
            (Language::PtBr, TweakId::DisableFastStartup) => "Desativar inicialização rápida",
            (Language::PtBr, TweakId::DisableBackgroundApps) => "Bloquear apps em segundo plano",
            (Language::PtBr, TweakId::DisableSysMain) => "Desativar pré-carregamento de apps",
            (Language::PtBr, TweakId::DisableDeliveryOptP2p) => "Não enviar atualizações a outros PCs",

            (Language::En, TweakId::RemoveCopilot) => "Remove Copilot",
            (Language::En, TweakId::DisableRecall) => "Turn off Recall",
            (Language::En, TweakId::DisableClickToDo) => "Turn off Click to Do",
            (Language::En, TweakId::DisableEdgeCopilot) => "Remove Copilot from Edge",
            (Language::En, TweakId::UpdatesSafePause) => "Pause automatic updates",
            (Language::En, TweakId::UpdatesFullBlock) => "Block Windows Update",
            (Language::En, TweakId::DisableTelemetry) => "Turn off telemetry",
            (Language::En, TweakId::DisableAdvertisingId) => "Turn off advertising ID",
            (Language::En, TweakId::DisableActivityHistory) => "Turn off activity history",
            (Language::En, TweakId::DisableFeedback) => "Turn off feedback requests",
            (Language::En, TweakId::DisableTelemetryTasks) => "Turn off diagnostic tasks",
            (Language::En, TweakId::DisableWidgets) => "Turn off widgets",
            (Language::En, TweakId::DisableStartBingSearch) => "Remove Bing from Start",
            (Language::En, TweakId::ClassicContextMenu) => "Classic right-click menu",
            (Language::En, TweakId::DisableAdsAndSuggestions) => "Remove ads and suggestions",
            (Language::En, TweakId::DisableEdgeBackground) => "Stop Edge in the background",
            (Language::En, TweakId::RemoveOneDrive) => "Remove OneDrive",
            (Language::En, TweakId::UltimatePerformancePlan) => "Ultimate Performance plan",
            (Language::En, TweakId::EnableGameMode) => "Game Mode",
            (Language::En, TweakId::DisableHibernation) => "Turn off hibernation",
            (Language::En, TweakId::DisableFastStartup) => "Turn off fast startup",
            (Language::En, TweakId::DisableBackgroundApps) => "Block background apps",
            (Language::En, TweakId::DisableSysMain) => "Turn off app preloading",
            (Language::En, TweakId::DisableDeliveryOptP2p) => "Don't share updates with other PCs",

            (Language::Es, TweakId::RemoveCopilot) => "Quitar Copilot",
            (Language::Es, TweakId::DisableRecall) => "Desactivar Recall",
            (Language::Es, TweakId::DisableClickToDo) => "Desactivar Click to Do",
            (Language::Es, TweakId::DisableEdgeCopilot) => "Quitar Copilot de Edge",
            (Language::Es, TweakId::UpdatesSafePause) => "Pausar actualizaciones automáticas",
            (Language::Es, TweakId::UpdatesFullBlock) => "Bloquear Windows Update",
            (Language::Es, TweakId::DisableTelemetry) => "Desactivar telemetría",
            (Language::Es, TweakId::DisableAdvertisingId) => "Desactivar ID de publicidad",
            (Language::Es, TweakId::DisableActivityHistory) => "Desactivar historial de actividad",
            (Language::Es, TweakId::DisableFeedback) => "Desactivar solicitudes de comentarios",
            (Language::Es, TweakId::DisableTelemetryTasks) => "Desactivar tareas de diagnóstico",
            (Language::Es, TweakId::DisableWidgets) => "Desactivar widgets",
            (Language::Es, TweakId::DisableStartBingSearch) => "Quitar Bing del menú Inicio",
            (Language::Es, TweakId::ClassicContextMenu) => "Menú contextual clásico",
            (Language::Es, TweakId::DisableAdsAndSuggestions) => "Quitar anuncios y sugerencias",
            (Language::Es, TweakId::DisableEdgeBackground) => "Detener Edge en segundo plano",
            (Language::Es, TweakId::RemoveOneDrive) => "Quitar OneDrive",
            (Language::Es, TweakId::UltimatePerformancePlan) => "Plan Máximo rendimiento",
            (Language::Es, TweakId::EnableGameMode) => "Modo de juego",
            (Language::Es, TweakId::DisableHibernation) => "Desactivar hibernación",
            (Language::Es, TweakId::DisableFastStartup) => "Desactivar inicio rápido",
            (Language::Es, TweakId::DisableBackgroundApps) => "Bloquear apps en segundo plano",
            (Language::Es, TweakId::DisableSysMain) => "Desactivar precarga de apps",
            (Language::Es, TweakId::DisableDeliveryOptP2p) => "No compartir actualizaciones con otros PC",

            (Language::De, TweakId::RemoveCopilot) => "Copilot entfernen",
            (Language::De, TweakId::DisableRecall) => "Recall ausschalten",
            (Language::De, TweakId::DisableClickToDo) => "Click to Do ausschalten",
            (Language::De, TweakId::DisableEdgeCopilot) => "Copilot aus Edge entfernen",
            (Language::De, TweakId::UpdatesSafePause) => "Automatische Updates pausieren",
            (Language::De, TweakId::UpdatesFullBlock) => "Windows Update sperren",
            (Language::De, TweakId::DisableTelemetry) => "Telemetrie ausschalten",
            (Language::De, TweakId::DisableAdvertisingId) => "Werbe-ID ausschalten",
            (Language::De, TweakId::DisableActivityHistory) => "Aktivitätsverlauf ausschalten",
            (Language::De, TweakId::DisableFeedback) => "Feedbackanfragen ausschalten",
            (Language::De, TweakId::DisableTelemetryTasks) => "Diagnoseaufgaben ausschalten",
            (Language::De, TweakId::DisableWidgets) => "Widgets ausschalten",
            (Language::De, TweakId::DisableStartBingSearch) => "Bing aus dem Startmenü entfernen",
            (Language::De, TweakId::ClassicContextMenu) => "Klassisches Kontextmenü",
            (Language::De, TweakId::DisableAdsAndSuggestions) => "Werbung und Vorschläge entfernen",
            (Language::De, TweakId::DisableEdgeBackground) => "Edge im Hintergrund stoppen",
            (Language::De, TweakId::RemoveOneDrive) => "OneDrive entfernen",
            (Language::De, TweakId::UltimatePerformancePlan) => "Energiesparplan Ultimative Leistung",
            (Language::De, TweakId::EnableGameMode) => "Spielmodus",
            (Language::De, TweakId::DisableHibernation) => "Ruhezustand ausschalten",
            (Language::De, TweakId::DisableFastStartup) => "Schnellstart ausschalten",
            (Language::De, TweakId::DisableBackgroundApps) => "Hintergrund-Apps sperren",
            (Language::De, TweakId::DisableSysMain) => "App-Vorabladen ausschalten",
            (Language::De, TweakId::DisableDeliveryOptP2p) => "Updates nicht mit anderen PCs teilen",

            (Language::Ru, TweakId::RemoveCopilot) => "Удалить Copilot",
            (Language::Ru, TweakId::DisableRecall) => "Отключить Recall",
            (Language::Ru, TweakId::DisableClickToDo) => "Отключить Click to Do",
            (Language::Ru, TweakId::DisableEdgeCopilot) => "Убрать Copilot из Edge",
            (Language::Ru, TweakId::UpdatesSafePause) => "Приостановить автообновления",
            (Language::Ru, TweakId::UpdatesFullBlock) => "Заблокировать Windows Update",
            (Language::Ru, TweakId::DisableTelemetry) => "Отключить телеметрию",
            (Language::Ru, TweakId::DisableAdvertisingId) => "Отключить рекламный идентификатор",
            (Language::Ru, TweakId::DisableActivityHistory) => "Отключить журнал действий",
            (Language::Ru, TweakId::DisableFeedback) => "Отключить запросы отзывов",
            (Language::Ru, TweakId::DisableTelemetryTasks) => "Отключить задачи диагностики",
            (Language::Ru, TweakId::DisableWidgets) => "Отключить виджеты",
            (Language::Ru, TweakId::DisableStartBingSearch) => "Убрать Bing из меню «Пуск»",
            (Language::Ru, TweakId::ClassicContextMenu) => "Классическое контекстное меню",
            (Language::Ru, TweakId::DisableAdsAndSuggestions) => "Убрать рекламу и советы",
            (Language::Ru, TweakId::DisableEdgeBackground) => "Остановить Edge в фоне",
            (Language::Ru, TweakId::RemoveOneDrive) => "Удалить OneDrive",
            (Language::Ru, TweakId::UltimatePerformancePlan) => "Схема «Максимальная производительность»",
            (Language::Ru, TweakId::EnableGameMode) => "Игровой режим",
            (Language::Ru, TweakId::DisableHibernation) => "Отключить гибернацию",
            (Language::Ru, TweakId::DisableFastStartup) => "Отключить быстрый запуск",
            (Language::Ru, TweakId::DisableBackgroundApps) => "Запретить фоновые приложения",
            (Language::Ru, TweakId::DisableSysMain) => "Отключить предзагрузку приложений",
            (Language::Ru, TweakId::DisableDeliveryOptP2p) => "Не раздавать обновления другим ПК",

            (Language::Zh, TweakId::RemoveCopilot) => "移除 Copilot",
            (Language::Zh, TweakId::DisableRecall) => "关闭 Recall",
            (Language::Zh, TweakId::DisableClickToDo) => "关闭 Click to Do",
            (Language::Zh, TweakId::DisableEdgeCopilot) => "移除 Edge 中的 Copilot",
            (Language::Zh, TweakId::UpdatesSafePause) => "暂停自动更新",
            (Language::Zh, TweakId::UpdatesFullBlock) => "禁用 Windows 更新",
            (Language::Zh, TweakId::DisableTelemetry) => "关闭遥测",
            (Language::Zh, TweakId::DisableAdvertisingId) => "关闭广告 ID",
            (Language::Zh, TweakId::DisableActivityHistory) => "关闭活动历史记录",
            (Language::Zh, TweakId::DisableFeedback) => "关闭反馈请求",
            (Language::Zh, TweakId::DisableTelemetryTasks) => "关闭诊断任务",
            (Language::Zh, TweakId::DisableWidgets) => "关闭小组件",
            (Language::Zh, TweakId::DisableStartBingSearch) => "移除开始菜单中的 Bing",
            (Language::Zh, TweakId::ClassicContextMenu) => "经典右键菜单",
            (Language::Zh, TweakId::DisableAdsAndSuggestions) => "移除广告和推荐",
            (Language::Zh, TweakId::DisableEdgeBackground) => "禁止 Edge 后台运行",
            (Language::Zh, TweakId::RemoveOneDrive) => "移除 OneDrive",
            (Language::Zh, TweakId::UltimatePerformancePlan) => "卓越性能电源计划",
            (Language::Zh, TweakId::EnableGameMode) => "游戏模式",
            (Language::Zh, TweakId::DisableHibernation) => "关闭休眠",
            (Language::Zh, TweakId::DisableFastStartup) => "关闭快速启动",
            (Language::Zh, TweakId::DisableBackgroundApps) => "禁止后台应用",
            (Language::Zh, TweakId::DisableSysMain) => "关闭应用预加载",
            (Language::Zh, TweakId::DisableDeliveryOptP2p) => "不向其他电脑分享更新",
        }
    }

    pub fn tweak_desc(&self, id: TweakId) -> &'static str {
        match (self.lang, id) {
            (Language::PtBr, TweakId::DisableSetupPrompts) => "Oculta lembretes para concluir a configuração e telas de boas-vindas depois de atualizações.",
            (Language::En, TweakId::DisableSetupPrompts) => "Hides finish-setup reminders and welcome screens after updates.",
            (Language::Es, TweakId::DisableSetupPrompts) => "Oculta los recordatorios de configuración y las pantallas de bienvenida tras las actualizaciones.",
            (Language::De, TweakId::DisableSetupPrompts) => "Blendet Einrichtungserinnerungen und Willkommensseiten nach Updates aus.",
            (Language::Ru, TweakId::DisableSetupPrompts) => "Скрывает напоминания о завершении настройки и экраны приветствия после обновлений.",
            (Language::Zh, TweakId::DisableSetupPrompts) => "隐藏更新后的设置提醒和欢迎屏幕。",
            (Language::PtBr, TweakId::ShowFileExtensions) => "Exibe extensões como .exe, .pdf e .zip no Explorador.",
            (Language::En, TweakId::ShowFileExtensions) => "Shows extensions such as .exe, .pdf and .zip in File Explorer.",
            (Language::Es, TweakId::ShowFileExtensions) => "Muestra extensiones como .exe, .pdf y .zip en el Explorador.",
            (Language::De, TweakId::ShowFileExtensions) => "Zeigt Erweiterungen wie .exe, .pdf und .zip im Explorer an.",
            (Language::Ru, TweakId::ShowFileExtensions) => "Показывает в Проводнике расширения .exe, .pdf, .zip и другие.",
            (Language::Zh, TweakId::ShowFileExtensions) => "在文件资源管理器中显示 .exe、.pdf 和 .zip 等扩展名。",
            (Language::PtBr, TweakId::ExplorerThisPc) => "Mostra suas unidades ao abrir uma nova janela do Explorador.",
            (Language::En, TweakId::ExplorerThisPc) => "Shows your drives when you open a new File Explorer window.",
            (Language::Es, TweakId::ExplorerThisPc) => "Muestra tus unidades al abrir una ventana nueva del Explorador.",
            (Language::De, TweakId::ExplorerThisPc) => "Zeigt beim Öffnen eines neuen Explorer-Fensters die Laufwerke an.",
            (Language::Ru, TweakId::ExplorerThisPc) => "Показывает диски в новом окне Проводника.",
            (Language::Zh, TweakId::ExplorerThisPc) => "新建文件资源管理器窗口时显示驱动器。",
            (Language::PtBr, TweakId::TaskbarEndTask) => "Adiciona ao menu do botão direito a opção de fechar um app à força.",
            (Language::En, TweakId::TaskbarEndTask) => "Adds an option to force-close apps to the right-click menu.",
            (Language::Es, TweakId::TaskbarEndTask) => "Añade al menú contextual la opción de forzar el cierre de aplicaciones.",
            (Language::De, TweakId::TaskbarEndTask) => "Ergänzt das Kontextmenü um eine Option zum erzwungenen Schließen von Apps.",
            (Language::Ru, TweakId::TaskbarEndTask) => "Добавляет в контекстное меню принудительное закрытие приложений.",
            (Language::Zh, TweakId::TaskbarEndTask) => "在右键菜单中添加强制关闭应用的选项。",
            (Language::PtBr, TweakId::CleanEdge) => "Desativa o feed da nova aba e sugestões de compras. O Edge pode indicar que é gerenciado.",
            (Language::En, TweakId::CleanEdge) => "Turns off the new-tab feed and shopping suggestions. Edge may show that it is managed.",
            (Language::Es, TweakId::CleanEdge) => "Desactiva el contenido de la nueva pestaña y las sugerencias de compras. Edge puede indicar que está administrado.",
            (Language::De, TweakId::CleanEdge) => "Deaktiviert den Feed auf neuen Tabs und Shopping-Tipps. Edge kann als verwaltet angezeigt werden.",
            (Language::Ru, TweakId::CleanEdge) => "Отключает ленту на новой вкладке и предложения покупок. В Edge может появиться пометка об управлении.",
            (Language::Zh, TweakId::CleanEdge) => "关闭新标签页信息流和购物建议。Edge 可能显示浏览器受管理。",
            (Language::PtBr, TweakId::ExcludeUpdateDrivers) => "Separa os drivers das atualizações de qualidade do Windows. Disponível a partir da edição Pro.",
            (Language::En, TweakId::ExcludeUpdateDrivers) => "Keeps drivers out of Windows quality updates. Available on Pro and supported enterprise editions.",
            (Language::Es, TweakId::ExcludeUpdateDrivers) => "Separa los controladores de las actualizaciones de calidad. Disponible desde la edición Pro.",
            (Language::De, TweakId::ExcludeUpdateDrivers) => "Schließt Treiber aus Windows-Qualitätsupdates aus. Verfügbar ab der Pro-Edition.",
            (Language::Ru, TweakId::ExcludeUpdateDrivers) => "Исключает драйверы из обновлений качества Windows. Доступно начиная с редакции Pro.",
            (Language::Zh, TweakId::ExcludeUpdateDrivers) => "Windows 质量更新将排除驱动程序。适用于专业版及受支持的企业版本。",
            (Language::PtBr, TweakId::DeferFeatureUpdates) => "Adia atualizações de versão. Correções de segurança seguem a configuração atual.",
            (Language::En, TweakId::DeferFeatureUpdates) => "Defers feature updates. Security fixes follow your current settings.",
            (Language::Es, TweakId::DeferFeatureUpdates) => "Aplaza las actualizaciones de versión. Las correcciones de seguridad siguen la configuración actual.",
            (Language::De, TweakId::DeferFeatureUpdates) => "Verschiebt Versionsupdates. Sicherheitskorrekturen folgen den aktuellen Einstellungen.",
            (Language::Ru, TweakId::DeferFeatureUpdates) => "Откладывает новые версии Windows. Исправления безопасности следуют текущим настройкам.",
            (Language::Zh, TweakId::DeferFeatureUpdates) => "推迟 Windows 版本更新。安全补丁遵循当前设置。",
            (Language::PtBr, TweakId::RemoveCopilot) => "Desinstala o Copilot e impede que ele volte",
            (Language::PtBr, TweakId::DisableRecall) => "Impede que o Windows salve capturas da sua tela",
            (Language::PtBr, TweakId::DisableClickToDo) => "Desliga as ações de IA sobre o que está na tela",
            (Language::PtBr, TweakId::DisableEdgeCopilot) => "Esconde o botão e a barra lateral do Copilot no Edge",
            (Language::PtBr, TweakId::UpdatesSafePause) => "Mantém a pausa configurada por até dez anos, até você reverter.",
            (Language::PtBr, TweakId::UpdatesFullBlock) => "Desliga o Windows Update e bloqueia até as atualizações de segurança",
            (Language::PtBr, TweakId::DisableTelemetry) => "Envia o mínimo de dados de diagnóstico à Microsoft",
            (Language::PtBr, TweakId::DisableAdvertisingId) => "Os apps param de usar seu perfil para mostrar anúncios",
            (Language::PtBr, TweakId::DisableActivityHistory) => "Para de registrar o que você faz no PC",
            (Language::PtBr, TweakId::DisableFeedback) => "O Windows para de pedir sua opinião",
            (Language::PtBr, TweakId::DisableTelemetryTasks) => "Desliga tarefas agendadas que coletam dados de uso",
            (Language::PtBr, TweakId::DisableWidgets) => "Tira o painel de widgets e notícias da barra de tarefas",
            (Language::PtBr, TweakId::DisableStartBingSearch) => "A pesquisa mostra só o que está no seu PC",
            (Language::PtBr, TweakId::ClassicContextMenu) => "Mostra tudo sem passar por “Mostrar mais opções”",
            (Language::PtBr, TweakId::DisableAdsAndSuggestions) => "Tira apps sugeridos, dicas e propagandas do Windows",
            (Language::PtBr, TweakId::DisableEdgeBackground) => "O Edge não fica aberto escondido gastando memória",
            (Language::PtBr, TweakId::RemoveOneDrive) => "Desinstala o OneDrive sem apagar seus arquivos",
            (Language::PtBr, TweakId::UltimatePerformancePlan) => "Mais velocidade em desktops. Gasta mais bateria em notebooks.",
            (Language::PtBr, TweakId::EnableGameMode) => "Dá prioridade ao jogo que está aberto",
            (Language::PtBr, TweakId::DisableHibernation) => "Libera vários GB no disco C",
            (Language::PtBr, TweakId::DisableFastStartup) => "Desliga o PC por completo. Evita falhas de driver e de dual boot.",
            (Language::PtBr, TweakId::DisableBackgroundApps) => "Apps da Microsoft Store param de rodar escondidos. Notificações podem atrasar.",
            (Language::PtBr, TweakId::DisableSysMain) => "Desliga o serviço SysMain. Ajuda em PCs com HD e pouca memória.",
            (Language::PtBr, TweakId::DisableDeliveryOptP2p) => "Desliga a Otimização de Entrega e economiza sua internet",

            (Language::En, TweakId::RemoveCopilot) => "Uninstalls Copilot and keeps it from coming back",
            (Language::En, TweakId::DisableRecall) => "Stops Windows from saving snapshots of your screen",
            (Language::En, TweakId::DisableClickToDo) => "Turns off AI actions on what's on your screen",
            (Language::En, TweakId::DisableEdgeCopilot) => "Hides the Copilot button and sidebar in Edge",
            (Language::En, TweakId::UpdatesSafePause) => "Keeps the ten-year pause active until you undo it.",
            (Language::En, TweakId::UpdatesFullBlock) => "Turns off Windows Update and blocks security fixes too",
            (Language::En, TweakId::DisableTelemetry) => "Sends Microsoft the minimum diagnostic data",
            (Language::En, TweakId::DisableAdvertisingId) => "Apps stop using your profile to show ads",
            (Language::En, TweakId::DisableActivityHistory) => "Stops recording what you do on your PC",
            (Language::En, TweakId::DisableFeedback) => "Windows stops asking for your opinion",
            (Language::En, TweakId::DisableTelemetryTasks) => "Turns off scheduled tasks that collect usage data",
            (Language::En, TweakId::DisableWidgets) => "Removes the widgets and news panel from the taskbar",
            (Language::En, TweakId::DisableStartBingSearch) => "Search shows only what's on your PC",
            (Language::En, TweakId::ClassicContextMenu) => "Shows everything without “Show more options”",
            (Language::En, TweakId::DisableAdsAndSuggestions) => "Removes suggested apps, tips and promotions from Windows",
            (Language::En, TweakId::DisableEdgeBackground) => "Edge no longer stays open in the background using memory",
            (Language::En, TweakId::RemoveOneDrive) => "Uninstalls OneDrive without deleting your files",
            (Language::En, TweakId::UltimatePerformancePlan) => "More speed on desktops. Uses more battery on laptops.",
            (Language::En, TweakId::EnableGameMode) => "Gives priority to the game you're playing",
            (Language::En, TweakId::DisableHibernation) => "Frees several GB on drive C",
            (Language::En, TweakId::DisableFastStartup) => "Shuts the PC down fully. Avoids driver and dual boot issues.",
            (Language::En, TweakId::DisableBackgroundApps) => "Store apps stop running in the background. Notifications may be delayed.",
            (Language::En, TweakId::DisableSysMain) => "Turns off the SysMain service. Helps on PCs with a hard drive and little RAM.",
            (Language::En, TweakId::DisableDeliveryOptP2p) => "Turns off Delivery Optimization and saves your bandwidth",

            (Language::Es, TweakId::RemoveCopilot) => "Desinstala Copilot y evita que vuelva",
            (Language::Es, TweakId::DisableRecall) => "Evita que Windows guarde capturas de tu pantalla",
            (Language::Es, TweakId::DisableClickToDo) => "Apaga las acciones de IA sobre lo que ves en pantalla",
            (Language::Es, TweakId::DisableEdgeCopilot) => "Oculta el botón y la barra lateral de Copilot en Edge",
            (Language::Es, TweakId::UpdatesSafePause) => "Mantiene la pausa de hasta diez años hasta que la reviertas.",
            (Language::Es, TweakId::UpdatesFullBlock) => "Apaga Windows Update y bloquea también las actualizaciones de seguridad",
            (Language::Es, TweakId::DisableTelemetry) => "Envía a Microsoft el mínimo de datos de diagnóstico",
            (Language::Es, TweakId::DisableAdvertisingId) => "Las apps dejan de usar tu perfil para mostrarte anuncios",
            (Language::Es, TweakId::DisableActivityHistory) => "Deja de registrar lo que haces en el PC",
            (Language::Es, TweakId::DisableFeedback) => "Windows deja de pedir tu opinión",
            (Language::Es, TweakId::DisableTelemetryTasks) => "Apaga tareas programadas que recopilan datos de uso",
            (Language::Es, TweakId::DisableWidgets) => "Quita el panel de widgets y noticias de la barra de tareas",
            (Language::Es, TweakId::DisableStartBingSearch) => "La búsqueda muestra solo lo que hay en tu PC",
            (Language::Es, TweakId::ClassicContextMenu) => "Muestra todo sin pasar por “Mostrar más opciones”",
            (Language::Es, TweakId::DisableAdsAndSuggestions) => "Quita apps sugeridas, consejos y promociones de Windows",
            (Language::Es, TweakId::DisableEdgeBackground) => "Edge ya no se queda abierto en segundo plano gastando memoria",
            (Language::Es, TweakId::RemoveOneDrive) => "Desinstala OneDrive sin borrar tus archivos",
            (Language::Es, TweakId::UltimatePerformancePlan) => "Más velocidad en equipos de escritorio. Gasta más batería en portátiles.",
            (Language::Es, TweakId::EnableGameMode) => "Da prioridad al juego que tienes abierto",
            (Language::Es, TweakId::DisableHibernation) => "Libera varios GB en el disco C",
            (Language::Es, TweakId::DisableFastStartup) => "Apaga el PC por completo. Evita fallos de drivers y de arranque dual.",
            (Language::Es, TweakId::DisableBackgroundApps) => "Las apps de Microsoft Store dejan de ejecutarse en segundo plano. Las notificaciones pueden retrasarse.",
            (Language::Es, TweakId::DisableSysMain) => "Apaga el servicio SysMain. Ayuda en PC con disco duro y poca RAM.",
            (Language::Es, TweakId::DisableDeliveryOptP2p) => "Desactiva la Optimización de distribución y ahorra datos",

            (Language::De, TweakId::RemoveCopilot) => "Deinstalliert Copilot und verhindert eine Neuinstallation",
            (Language::De, TweakId::DisableRecall) => "Windows speichert keine Aufnahmen Ihres Bildschirms mehr",
            (Language::De, TweakId::DisableClickToDo) => "Schaltet KI-Aktionen für Bildschirminhalte aus",
            (Language::De, TweakId::DisableEdgeCopilot) => "Blendet Copilot-Schaltfläche und Seitenleiste in Edge aus",
            (Language::De, TweakId::UpdatesSafePause) => "Die Pause bleibt bis zu zehn Jahre aktiv, bis Sie sie rückgängig machen.",
            (Language::De, TweakId::UpdatesFullBlock) => "Schaltet Windows Update aus und blockiert auch Sicherheitsupdates",
            (Language::De, TweakId::DisableTelemetry) => "Sendet nur minimale Diagnosedaten an Microsoft",
            (Language::De, TweakId::DisableAdvertisingId) => "Apps nutzen Ihr Profil nicht mehr für Werbung",
            (Language::De, TweakId::DisableActivityHistory) => "Windows zeichnet nicht mehr auf, was Sie am PC tun",
            (Language::De, TweakId::DisableFeedback) => "Windows fragt nicht mehr nach Ihrer Meinung",
            (Language::De, TweakId::DisableTelemetryTasks) => "Schaltet geplante Aufgaben aus, die Nutzungsdaten sammeln",
            (Language::De, TweakId::DisableWidgets) => "Entfernt Widgets und News aus der Taskleiste",
            (Language::De, TweakId::DisableStartBingSearch) => "Die Suche zeigt nur Inhalte auf Ihrem PC",
            (Language::De, TweakId::ClassicContextMenu) => "Zeigt alles ohne „Weitere Optionen anzeigen“",
            (Language::De, TweakId::DisableAdsAndSuggestions) => "Entfernt App-Vorschläge, Tipps und Werbung aus Windows",
            (Language::De, TweakId::DisableEdgeBackground) => "Edge bleibt nicht mehr im Hintergrund offen und belegt keinen Speicher",
            (Language::De, TweakId::RemoveOneDrive) => "Deinstalliert OneDrive, ohne Ihre Dateien zu löschen",
            (Language::De, TweakId::UltimatePerformancePlan) => "Mehr Tempo am Desktop. Verbraucht am Laptop mehr Akku.",
            (Language::De, TweakId::EnableGameMode) => "Gibt dem laufenden Spiel Vorrang",
            (Language::De, TweakId::DisableHibernation) => "Gibt mehrere GB auf Laufwerk C frei",
            (Language::De, TweakId::DisableFastStartup) => "Fährt den PC vollständig herunter. Vermeidet Treiber- und Dual-Boot-Probleme.",
            (Language::De, TweakId::DisableBackgroundApps) => "Store-Apps laufen nicht mehr im Hintergrund. Benachrichtigungen können sich verzögern.",
            (Language::De, TweakId::DisableSysMain) => "Schaltet den Dienst SysMain aus. Hilft bei PCs mit Festplatte und wenig RAM.",
            (Language::De, TweakId::DisableDeliveryOptP2p) => "Schaltet die Übermittlungsoptimierung aus und spart Bandbreite",

            (Language::Ru, TweakId::RemoveCopilot) => "Удаляет Copilot и не даёт ему вернуться",
            (Language::Ru, TweakId::DisableRecall) => "Windows перестаёт сохранять снимки вашего экрана",
            (Language::Ru, TweakId::DisableClickToDo) => "Отключает ИИ-действия для содержимого экрана",
            (Language::Ru, TweakId::DisableEdgeCopilot) => "Скрывает кнопку и панель Copilot в Edge",
            (Language::Ru, TweakId::UpdatesSafePause) => "Пауза сохраняется до десяти лет, пока вы её не отмените.",
            (Language::Ru, TweakId::UpdatesFullBlock) => "Отключает Windows Update и блокирует даже исправления безопасности",
            (Language::Ru, TweakId::DisableTelemetry) => "Microsoft получает минимум диагностических данных",
            (Language::Ru, TweakId::DisableAdvertisingId) => "Приложения перестают показывать рекламу по вашему профилю",
            (Language::Ru, TweakId::DisableActivityHistory) => "Windows перестаёт записывать, что вы делаете на ПК",
            (Language::Ru, TweakId::DisableFeedback) => "Windows перестаёт спрашивать ваше мнение",
            (Language::Ru, TweakId::DisableTelemetryTasks) => "Отключает задачи, которые собирают данные об использовании",
            (Language::Ru, TweakId::DisableWidgets) => "Убирает панель виджетов и новостей с панели задач",
            (Language::Ru, TweakId::DisableStartBingSearch) => "Поиск показывает только то, что есть на ПК",
            (Language::Ru, TweakId::ClassicContextMenu) => "Все пункты сразу, без «Показать дополнительные параметры»",
            (Language::Ru, TweakId::DisableAdsAndSuggestions) => "Убирает рекомендуемые приложения, советы и рекламу Windows",
            (Language::Ru, TweakId::DisableEdgeBackground) => "Edge больше не висит в фоне и не занимает память",
            (Language::Ru, TweakId::RemoveOneDrive) => "Удаляет OneDrive, но ваши файлы остаются",
            (Language::Ru, TweakId::UltimatePerformancePlan) => "Быстрее на настольных ПК. На ноутбуке быстрее садится батарея.",
            (Language::Ru, TweakId::EnableGameMode) => "Отдаёт приоритет запущенной игре",
            (Language::Ru, TweakId::DisableHibernation) => "Освобождает несколько ГБ на диске C",
            (Language::Ru, TweakId::DisableFastStartup) => "Полное выключение ПК. Меньше сбоев драйверов и проблем с двумя системами.",
            (Language::Ru, TweakId::DisableBackgroundApps) => "Приложения из Store не работают в фоне. Уведомления могут задерживаться.",
            (Language::Ru, TweakId::DisableSysMain) => "Отключает службу SysMain. Помогает на ПК с HDD и малым объёмом ОЗУ.",
            (Language::Ru, TweakId::DisableDeliveryOptP2p) => "Отключает оптимизацию доставки и экономит трафик",

            (Language::Zh, TweakId::RemoveCopilot) => "卸载 Copilot 并防止它再次出现",
            (Language::Zh, TweakId::DisableRecall) => "Windows 不再保存屏幕快照",
            (Language::Zh, TweakId::DisableClickToDo) => "关闭针对屏幕内容的 AI 操作",
            (Language::Zh, TweakId::DisableEdgeCopilot) => "隐藏 Edge 里的 Copilot 按钮和侧边栏",
            (Language::Zh, TweakId::UpdatesSafePause) => "保留最长十年的暂停设置，直到你撤销。",
            (Language::Zh, TweakId::UpdatesFullBlock) => "关闭所有更新服务，包括安全更新",
            (Language::Zh, TweakId::DisableTelemetry) => "只向 Microsoft 发送最少的诊断数据",
            (Language::Zh, TweakId::DisableAdvertisingId) => "应用不再根据你的资料展示广告",
            (Language::Zh, TweakId::DisableActivityHistory) => "不再记录你在电脑上的操作",
            (Language::Zh, TweakId::DisableFeedback) => "Windows 不再询问你的意见",
            (Language::Zh, TweakId::DisableTelemetryTasks) => "关闭收集使用数据的计划任务",
            (Language::Zh, TweakId::DisableWidgets) => "从任务栏移除小组件和资讯面板",
            (Language::Zh, TweakId::DisableStartBingSearch) => "搜索只显示电脑上的内容",
            (Language::Zh, TweakId::ClassicContextMenu) => "直接显示全部选项，无需点击“显示更多选项”",
            (Language::Zh, TweakId::DisableAdsAndSuggestions) => "移除 Windows 中的推荐应用、提示和广告",
            (Language::Zh, TweakId::DisableEdgeBackground) => "Edge 不再在后台运行并占用内存",
            (Language::Zh, TweakId::RemoveOneDrive) => "卸载 OneDrive，不会删除你的文件",
            (Language::Zh, TweakId::UltimatePerformancePlan) => "台式机更快，笔记本会更耗电",
            (Language::Zh, TweakId::EnableGameMode) => "优先保障正在运行的游戏",
            (Language::Zh, TweakId::DisableHibernation) => "为 C 盘释放数 GB 空间",
            (Language::Zh, TweakId::DisableFastStartup) => "彻底关机，减少驱动和双系统问题",
            (Language::Zh, TweakId::DisableBackgroundApps) => "商店应用不再在后台运行，通知可能延迟",
            (Language::Zh, TweakId::DisableSysMain) => "关闭 SysMain 服务，对机械硬盘和小内存电脑有帮助",
            (Language::Zh, TweakId::DisableDeliveryOptP2p) => "关闭传递优化，节省网络流量",
        }
    }

    pub fn action_title(&self, action: ActionId) -> &'static str {
        match (self.lang, action) {
            (Language::PtBr, ActionId::CleanTempFiles) => "Limpar arquivos temporários",
            (Language::PtBr, ActionId::CleanUpdateCache) => "Limpar cache de atualizações",
            (Language::PtBr, ActionId::EmptyRecycleBin) => "Esvaziar Lixeira",
            (Language::PtBr, ActionId::CleanupWinSxs) => "Limpar componentes antigos",
            (Language::PtBr, ActionId::CreateRestorePoint) => "Criar ponto de restauração",
            (Language::PtBr, ActionId::RemoveBloatwareAppx) => "Remover apps desnecessários",
            (Language::PtBr, ActionId::FlushDns) => "Limpar cache DNS",
            (Language::PtBr, ActionId::ResetNetworkStack) => "Reparar conexão de rede",
            (Language::PtBr, ActionId::SetDnsCloudflare) => "Cloudflare",
            (Language::PtBr, ActionId::SetDnsGoogle) => "Google",
            (Language::PtBr, ActionId::SetDnsQuad9) => "Quad9",
            (Language::PtBr, ActionId::SetDnsDhcp) => "Automático",
            (Language::PtBr, ActionId::RestoreDnsOriginal) => "Original",
            (Language::PtBr, ActionId::RestartExplorer) => "Reiniciar o Explorador",

            (Language::En, ActionId::CleanTempFiles) => "Clean temporary files",
            (Language::En, ActionId::CleanUpdateCache) => "Clear update cache",
            (Language::En, ActionId::EmptyRecycleBin) => "Empty Recycle Bin",
            (Language::En, ActionId::CleanupWinSxs) => "Clean up old components",
            (Language::En, ActionId::CreateRestorePoint) => "Create restore point",
            (Language::En, ActionId::RemoveBloatwareAppx) => "Remove unneeded apps",
            (Language::En, ActionId::FlushDns) => "Clear DNS cache",
            (Language::En, ActionId::ResetNetworkStack) => "Repair network connection",
            (Language::En, ActionId::SetDnsCloudflare) => "Cloudflare",
            (Language::En, ActionId::SetDnsGoogle) => "Google",
            (Language::En, ActionId::SetDnsQuad9) => "Quad9",
            (Language::En, ActionId::SetDnsDhcp) => "Automatic",
            (Language::En, ActionId::RestoreDnsOriginal) => "Original",
            (Language::En, ActionId::RestartExplorer) => "Restart Explorer",

            (Language::Es, ActionId::CleanTempFiles) => "Limpiar archivos temporales",
            (Language::Es, ActionId::CleanUpdateCache) => "Limpiar caché de actualizaciones",
            (Language::Es, ActionId::EmptyRecycleBin) => "Vaciar Papelera de reciclaje",
            (Language::Es, ActionId::CleanupWinSxs) => "Limpiar componentes antiguos",
            (Language::Es, ActionId::CreateRestorePoint) => "Crear punto de restauración",
            (Language::Es, ActionId::RemoveBloatwareAppx) => "Quitar apps innecesarias",
            (Language::Es, ActionId::FlushDns) => "Vaciar caché DNS",
            (Language::Es, ActionId::ResetNetworkStack) => "Reparar conexión de red",
            (Language::Es, ActionId::SetDnsCloudflare) => "Cloudflare",
            (Language::Es, ActionId::SetDnsGoogle) => "Google",
            (Language::Es, ActionId::SetDnsQuad9) => "Quad9",
            (Language::Es, ActionId::SetDnsDhcp) => "Automático",
            (Language::Es, ActionId::RestoreDnsOriginal) => "Original",
            (Language::Es, ActionId::RestartExplorer) => "Reiniciar Explorador",

            (Language::De, ActionId::CleanTempFiles) => "Temporäre Dateien löschen",
            (Language::De, ActionId::CleanUpdateCache) => "Update-Cache leeren",
            (Language::De, ActionId::EmptyRecycleBin) => "Papierkorb leeren",
            (Language::De, ActionId::CleanupWinSxs) => "Alte Komponenten bereinigen",
            (Language::De, ActionId::CreateRestorePoint) => "Wiederherstellungspunkt erstellen",
            (Language::De, ActionId::RemoveBloatwareAppx) => "Unnötige Apps entfernen",
            (Language::De, ActionId::FlushDns) => "DNS-Cache leeren",
            (Language::De, ActionId::ResetNetworkStack) => "Netzwerkverbindung reparieren",
            (Language::De, ActionId::SetDnsCloudflare) => "Cloudflare",
            (Language::De, ActionId::SetDnsGoogle) => "Google",
            (Language::De, ActionId::SetDnsQuad9) => "Quad9",
            (Language::De, ActionId::SetDnsDhcp) => "Automatisch",
            (Language::De, ActionId::RestoreDnsOriginal) => "Original",
            (Language::De, ActionId::RestartExplorer) => "Explorer neu starten",

            (Language::Ru, ActionId::CleanTempFiles) => "Очистить временные файлы",
            (Language::Ru, ActionId::CleanUpdateCache) => "Очистить кэш обновлений",
            (Language::Ru, ActionId::EmptyRecycleBin) => "Очистить корзину",
            (Language::Ru, ActionId::CleanupWinSxs) => "Очистить старые компоненты",
            (Language::Ru, ActionId::CreateRestorePoint) => "Создать точку восстановления",
            (Language::Ru, ActionId::RemoveBloatwareAppx) => "Удалить ненужные приложения",
            (Language::Ru, ActionId::FlushDns) => "Очистить кэш DNS",
            (Language::Ru, ActionId::ResetNetworkStack) => "Исправить сетевое подключение",
            (Language::Ru, ActionId::SetDnsCloudflare) => "Cloudflare",
            (Language::Ru, ActionId::SetDnsGoogle) => "Google",
            (Language::Ru, ActionId::SetDnsQuad9) => "Quad9",
            (Language::Ru, ActionId::SetDnsDhcp) => "Автоматически",
            (Language::Ru, ActionId::RestoreDnsOriginal) => "Исходный",
            (Language::Ru, ActionId::RestartExplorer) => "Перезапустить Проводник",

            (Language::Zh, ActionId::CleanTempFiles) => "清理临时文件",
            (Language::Zh, ActionId::CleanUpdateCache) => "清理更新缓存",
            (Language::Zh, ActionId::EmptyRecycleBin) => "清空回收站",
            (Language::Zh, ActionId::CleanupWinSxs) => "清理旧组件",
            (Language::Zh, ActionId::CreateRestorePoint) => "创建还原点",
            (Language::Zh, ActionId::RemoveBloatwareAppx) => "移除不需要的应用",
            (Language::Zh, ActionId::FlushDns) => "清除 DNS 缓存",
            (Language::Zh, ActionId::ResetNetworkStack) => "修复网络连接",
            (Language::Zh, ActionId::SetDnsCloudflare) => "Cloudflare",
            (Language::Zh, ActionId::SetDnsGoogle) => "Google",
            (Language::Zh, ActionId::SetDnsQuad9) => "Quad9",
            (Language::Zh, ActionId::SetDnsDhcp) => "自动",
            (Language::Zh, ActionId::RestoreDnsOriginal) => "原始",
            (Language::Zh, ActionId::RestartExplorer) => "重启资源管理器",
        }
    }

    pub fn action_desc(&self, action: ActionId) -> &'static str {
        match (self.lang, action) {
            (Language::PtBr, ActionId::CleanTempFiles) => "Apaga arquivos temporários que não estão em uso",
            (Language::PtBr, ActionId::CleanUpdateCache) => "Apaga arquivos de atualização que já foram baixados",
            (Language::PtBr, ActionId::EmptyRecycleBin) => "Esvazia a Lixeira de todos os discos",
            (Language::PtBr, ActionId::CleanupWinSxs) => "Limpeza do WinSxS com DISM. Pode levar alguns minutos.",
            (Language::PtBr, ActionId::CreateRestorePoint) => "Salva o estado atual do Windows para voltar se precisar",
            (Language::PtBr, ActionId::RemoveBloatwareAppx) => "Tira apps pré-instalados. Microsoft Store e apps do sistema ficam.",
            (Language::PtBr, ActionId::FlushDns) => "Ajuda quando um site não abre",
            (Language::PtBr, ActionId::ResetNetworkStack) => "Reseta Winsock e TCP/IP. Exige reiniciar e apaga IP fixo.",
            (Language::PtBr, _) => "",

            (Language::En, ActionId::CleanTempFiles) => "Deletes temporary files that aren't in use",
            (Language::En, ActionId::CleanUpdateCache) => "Deletes update files that were already downloaded",
            (Language::En, ActionId::EmptyRecycleBin) => "Empties the Recycle Bin on every drive",
            (Language::En, ActionId::CleanupWinSxs) => "WinSxS cleanup with DISM. It can take a few minutes.",
            (Language::En, ActionId::CreateRestorePoint) => "Saves the current state of Windows so you can go back",
            (Language::En, ActionId::RemoveBloatwareAppx) => "Removes preinstalled apps. Microsoft Store and system apps stay.",
            (Language::En, ActionId::FlushDns) => "Helps when a website won't load",
            (Language::En, ActionId::ResetNetworkStack) => "Resets Winsock and TCP/IP. Needs a restart and clears a fixed IP.",
            (Language::En, _) => "",

            (Language::Es, ActionId::CleanTempFiles) => "Borra archivos temporales que no están en uso",
            (Language::Es, ActionId::CleanUpdateCache) => "Borra archivos de actualización ya descargados",
            (Language::Es, ActionId::EmptyRecycleBin) => "Vacía la Papelera de reciclaje de todas las unidades",
            (Language::Es, ActionId::CleanupWinSxs) => "Limpieza de WinSxS con DISM. Puede tardar unos minutos.",
            (Language::Es, ActionId::CreateRestorePoint) => "Guarda el estado actual de Windows para volver si hace falta",
            (Language::Es, ActionId::RemoveBloatwareAppx) => "Quita apps preinstaladas. Microsoft Store y las apps del sistema se quedan.",
            (Language::Es, ActionId::FlushDns) => "Ayuda cuando una web no carga",
            (Language::Es, ActionId::ResetNetworkStack) => "Restablece Winsock y TCP/IP. Hay que reiniciar y se borra la IP fija.",
            (Language::Es, _) => "",

            (Language::De, ActionId::CleanTempFiles) => "Löscht temporäre Dateien, die nicht verwendet werden",
            (Language::De, ActionId::CleanUpdateCache) => "Löscht bereits heruntergeladene Updatedateien",
            (Language::De, ActionId::EmptyRecycleBin) => "Leert den Papierkorb auf allen Laufwerken",
            (Language::De, ActionId::CleanupWinSxs) => "WinSxS-Bereinigung mit DISM. Kann einige Minuten dauern.",
            (Language::De, ActionId::CreateRestorePoint) => "Speichert den aktuellen Zustand von Windows für den Notfall",
            (Language::De, ActionId::RemoveBloatwareAppx) => "Entfernt vorinstallierte Apps. Microsoft Store und System-Apps bleiben.",
            (Language::De, ActionId::FlushDns) => "Hilft, wenn eine Website nicht lädt",
            (Language::De, ActionId::ResetNetworkStack) => "Setzt Winsock und TCP/IP zurück. Erfordert einen Neustart und löscht eine feste IP.",
            (Language::De, _) => "",

            (Language::Ru, ActionId::CleanTempFiles) => "Удаляет неиспользуемые временные файлы",
            (Language::Ru, ActionId::CleanUpdateCache) => "Удаляет уже скачанные файлы обновлений",
            (Language::Ru, ActionId::EmptyRecycleBin) => "Очищает корзину на всех дисках",
            (Language::Ru, ActionId::CleanupWinSxs) => "Очистка WinSxS через DISM. Может занять несколько минут.",
            (Language::Ru, ActionId::CreateRestorePoint) => "Сохраняет текущее состояние Windows, чтобы можно было вернуться",
            (Language::Ru, ActionId::RemoveBloatwareAppx) => "Удаляет предустановленные приложения. Microsoft Store и системные остаются.",
            (Language::Ru, ActionId::FlushDns) => "Помогает, если сайт не открывается",
            (Language::Ru, ActionId::ResetNetworkStack) => "Сбрасывает Winsock и TCP/IP. Нужна перезагрузка, статический IP сбросится.",
            (Language::Ru, _) => "",

            (Language::Zh, ActionId::CleanTempFiles) => "删除未在使用的临时文件",
            (Language::Zh, ActionId::CleanUpdateCache) => "删除已下载的更新文件",
            (Language::Zh, ActionId::EmptyRecycleBin) => "清空所有磁盘的回收站",
            (Language::Zh, ActionId::CleanupWinSxs) => "用 DISM 清理 WinSxS，可能需要几分钟",
            (Language::Zh, ActionId::CreateRestorePoint) => "保存 Windows 当前状态，需要时可以恢复",
            (Language::Zh, ActionId::RemoveBloatwareAppx) => "移除预装应用，保留 Microsoft Store 和系统应用",
            (Language::Zh, ActionId::FlushDns) => "网页打不开时可以试试",
            (Language::Zh, ActionId::ResetNetworkStack) => "重置 Winsock 和 TCP/IP，需要重启，固定 IP 会被清除",
            (Language::Zh, _) => "",
        }
    }

    pub fn risk_label(&self, risk: RiskLevel) -> &'static str {
        match (self.lang, risk) {
            (Language::PtBr, RiskLevel::Safe) => "Seguro",
            (Language::PtBr, RiskLevel::Advanced) => "Avançado",
            (Language::En, RiskLevel::Safe) => "Safe",
            (Language::En, RiskLevel::Advanced) => "Advanced",
            (Language::Es, RiskLevel::Safe) => "Seguro",
            (Language::Es, RiskLevel::Advanced) => "Avanzado",
            (Language::De, RiskLevel::Safe) => "Sicher",
            (Language::De, RiskLevel::Advanced) => "Erweitert",
            (Language::Ru, RiskLevel::Safe) => "Безопасно",
            (Language::Ru, RiskLevel::Advanced) => "Для опытных",
            (Language::Zh, RiskLevel::Safe) => "安全",
            (Language::Zh, RiskLevel::Advanced) => "高级",
        }
    }

    pub fn search_placeholder(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Buscar",
            Language::En => "Search",
            Language::Es => "Buscar",
            Language::De => "Suchen",
            Language::Ru => "Поиск",
            Language::Zh => "搜索",
        }
    }

    pub fn btn_run(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Executar",
            Language::En => "Run",
            Language::Es => "Ejecutar",
            Language::De => "Ausführen",
            Language::Ru => "Запустить",
            Language::Zh => "执行",
        }
    }

    pub fn btn_apply(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Aplicar",
            Language::En => "Apply",
            Language::Es => "Aplicar",
            Language::De => "Anwenden",
            Language::Ru => "Применить",
            Language::Zh => "应用",
        }
    }

    pub fn btn_revert(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Reverter",
            Language::En => "Revert",
            Language::Es => "Revertir",
            Language::De => "Zurücksetzen",
            Language::Ru => "Откатить",
            Language::Zh => "还原",
        }
    }

    pub fn btn_revert_all(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Restaurar tudo",
            Language::En => "Restore all",
            Language::Es => "Restaurar todo",
            Language::De => "Alles zurücksetzen",
            Language::Ru => "Вернуть всё",
            Language::Zh => "全部还原",
        }
    }

    pub fn btn_rescan(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Atualizar",
            Language::En => "Refresh",
            Language::Es => "Actualizar",
            Language::De => "Aktualisieren",
            Language::Ru => "Обновить",
            Language::Zh => "刷新",
        }
    }

    pub fn btn_export(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Exportar",
            Language::En => "Export",
            Language::Es => "Exportar",
            Language::De => "Exportieren",
            Language::Ru => "Экспорт",
            Language::Zh => "导出",
        }
    }

    pub fn btn_import(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Importar",
            Language::En => "Import",
            Language::Es => "Importar",
            Language::De => "Importieren",
            Language::Ru => "Импорт",
            Language::Zh => "导入",
        }
    }

    pub fn btn_undo(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Desfazer",
            Language::En => "Undo",
            Language::Es => "Deshacer",
            Language::De => "Rückgängig",
            Language::Ru => "Отменить",
            Language::Zh => "撤销",
        }
    }

    pub fn btn_confirm(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Confirmar",
            Language::En => "Confirm",
            Language::Es => "Confirmar",
            Language::De => "Bestätigen",
            Language::Ru => "Подтвердить",
            Language::Zh => "确认",
        }
    }

    pub fn btn_cancel(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Cancelar",
            Language::En => "Cancel",
            Language::Es => "Cancelar",
            Language::De => "Abbrechen",
            Language::Ru => "Отмена",
            Language::Zh => "取消",
        }
    }

    pub fn status_active_tweaks(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Otimizações ativas",
            Language::En => "Active optimizations",
            Language::Es => "Ajustes activos",
            Language::De => "Aktive Optimierungen",
            Language::Ru => "Активные оптимизации",
            Language::Zh => "已启用的优化",
        }
    }

    pub fn status_backups(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Backups salvos",
            Language::En => "Saved backups",
            Language::Es => "Copias guardadas",
            Language::De => "Gespeicherte Sicherungen",
            Language::Ru => "Резервные копии",
            Language::Zh => "已保存的备份",
        }
    }

    pub fn status_memory(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Memória",
            Language::En => "Memory",
            Language::Es => "Memoria",
            Language::De => "Arbeitsspeicher",
            Language::Ru => "Память",
            Language::Zh => "内存",
        }
    }

    pub fn status_dns(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Em uso",
            Language::En => "In use",
            Language::Es => "En uso",
            Language::De => "Aktiv",
            Language::Ru => "Используется",
            Language::Zh => "当前",
        }
    }

    pub fn admin_badge_warn(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Abra como administrador para aplicar mudanças",
            Language::En => "Run as administrator to apply changes",
            Language::Es => "Ejecuta como administrador para aplicar cambios",
            Language::De => "Starten Sie die App als Administrator, um Änderungen anzuwenden",
            Language::Ru => "Запустите от имени администратора, чтобы применять изменения",
            Language::Zh => "请以管理员身份运行以应用更改",
        }
    }

    pub fn working_label(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Aplicando",
            Language::En => "Working",
            Language::Es => "Aplicando",
            Language::De => "Wird ausgeführt",
            Language::Ru => "Выполняется",
            Language::Zh => "正在执行",
        }
    }


    pub fn bloat_found_label(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr => format!("{} apps encontrados", count),
            Language::En => format!("{} apps found", count),
            Language::Es => format!("{} apps encontradas", count),
            Language::De => format!("{} Apps gefunden", count),
            Language::Ru => format!("Найдено приложений: {}", count),
            Language::Zh => format!("找到 {} 个应用", count),
        }
    }

    pub fn onedrive_warning_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Remover o OneDrive?",
            Language::En => "Remove OneDrive?",
            Language::Es => "¿Quitar OneDrive?",
            Language::De => "OneDrive entfernen?",
            Language::Ru => "Удалить OneDrive?",
            Language::Zh => "移除 OneDrive？",
        }
    }

    pub fn onedrive_warning_body(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "O cliente do OneDrive ser? desinstalado e a sincroniza??o ficar? bloqueada. Arquivos locais ser?o preservados.",
            Language::En => "The OneDrive client will be uninstalled and syncing will be blocked. Local files will be kept.",
            Language::Es => "Se desinstalar? el cliente de OneDrive y se bloquear? la sincronizaci?n. Se conservar?n los archivos locales.",
            Language::De => "Der OneDrive-Client wird deinstalliert und die Synchronisierung gesperrt. Lokale Dateien bleiben erhalten.",
            Language::Ru => "?????? OneDrive ????? ??????, ????????????? ?????????????. ????????? ????? ??????????.",
            Language::Zh => "??? OneDrive ?????????????????",
        }
    }

    pub fn full_block_warning_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Bloquear o Windows Update?",
            Language::En => "Block Windows Update?",
            Language::Es => "¿Bloquear Windows Update?",
            Language::De => "Windows Update sperren?",
            Language::Ru => "Заблокировать Windows Update?",
            Language::Zh => "禁用 Windows 更新？",
        }
    }

    pub fn full_block_warning_body(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Seu PC para de receber atualizações, inclusive as de segurança, e a Microsoft Store pode parar de baixar apps. Dá para reverter quando quiser.",
            Language::En => "Your PC stops getting updates, including security fixes, and Microsoft Store may stop downloading apps. You can revert anytime.",
            Language::Es => "Tu PC deja de recibir actualizaciones, incluidas las de seguridad, y Microsoft Store puede dejar de descargar apps. Puedes revertirlo cuando quieras.",
            Language::De => "Ihr PC erhält keine Updates mehr, auch keine Sicherheitsupdates, und der Microsoft Store lädt eventuell keine Apps mehr. Sie können das jederzeit zurücksetzen.",
            Language::Ru => "ПК перестанет получать обновления, включая исправления безопасности, а Microsoft Store может перестать скачивать приложения. Это можно отменить в любой момент.",
            Language::Zh => "电脑将不再接收任何更新，包括安全更新，Microsoft Store 也可能无法下载应用。随时可以还原。",
        }
    }

    pub fn theme_label(&self, mode: crate::config::ThemeMode) -> &'static str {
        use crate::config::ThemeMode;
        match (self.lang, mode) {
            (Language::PtBr, ThemeMode::Auto) => "Sistema",
            (Language::PtBr, ThemeMode::Dark) => "Escuro",
            (Language::PtBr, ThemeMode::Light) => "Claro",
            (Language::En, ThemeMode::Auto) => "System",
            (Language::En, ThemeMode::Dark) => "Dark",
            (Language::En, ThemeMode::Light) => "Light",
            (Language::Es, ThemeMode::Auto) => "Sistema",
            (Language::Es, ThemeMode::Dark) => "Oscuro",
            (Language::Es, ThemeMode::Light) => "Claro",
            (Language::De, ThemeMode::Auto) => "System",
            (Language::De, ThemeMode::Dark) => "Dunkel",
            (Language::De, ThemeMode::Light) => "Hell",
            (Language::Ru, ThemeMode::Auto) => "Системная",
            (Language::Ru, ThemeMode::Dark) => "Тёмная",
            (Language::Ru, ThemeMode::Light) => "Светлая",
            (Language::Zh, ThemeMode::Auto) => "跟随系统",
            (Language::Zh, ThemeMode::Dark) => "深色",
            (Language::Zh, ThemeMode::Light) => "浅色",
        }
    }

    pub fn profiles_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Perfis prontos",
            Language::En => "Presets",
            Language::Es => "Perfiles",
            Language::De => "Profile",
            Language::Ru => "Готовые профили",
            Language::Zh => "预设方案",
        }
    }

    pub fn dns_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Trocar DNS",
            Language::En => "Change DNS",
            Language::Es => "Cambiar DNS",
            Language::De => "DNS ändern",
            Language::Ru => "Сменить DNS",
            Language::Zh => "切换 DNS",
        }
    }

    pub fn settings_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Configurações",
            Language::En => "Settings",
            Language::Es => "Configuración",
            Language::De => "Einstellungen",
            Language::Ru => "Настройки",
            Language::Zh => "设置",
        }
    }

    pub fn appearance_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Aparência",
            Language::En => "Appearance",
            Language::Es => "Apariencia",
            Language::De => "Darstellung",
            Language::Ru => "Оформление",
            Language::Zh => "外观",
        }
    }

    pub fn theme_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Tema",
            Language::En => "Theme",
            Language::Es => "Tema",
            Language::De => "Design",
            Language::Ru => "Тема",
            Language::Zh => "主题",
        }
    }

    pub fn language_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Idioma",
            Language::En => "Language",
            Language::Es => "Idioma",
            Language::De => "Sprache",
            Language::Ru => "Язык",
            Language::Zh => "语言",
        }
    }

    pub fn profile_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Perfil",
            Language::En => "Profile",
            Language::Es => "Perfil",
            Language::De => "Profil",
            Language::Ru => "Профиль",
            Language::Zh => "配置",
        }
    }

    pub fn profile_row_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Usar em outro PC",
            Language::En => "Use on another PC",
            Language::Es => "Usar en otro PC",
            Language::De => "Auf anderem PC nutzen",
            Language::Ru => "Перенести на другой ПК",
            Language::Zh => "在其他电脑上使用",
        }
    }

    pub fn profile_row_desc(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Salve suas escolhas em um arquivo",
            Language::En => "Save your choices to a file",
            Language::Es => "Guarda tus ajustes en un archivo",
            Language::De => "Speichern Sie Ihre Auswahl in einer Datei",
            Language::Ru => "Сохраните выбранные настройки в файл",
            Language::Zh => "把当前选择保存为文件",
        }
    }

    pub fn backup_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Backup",
            Language::En => "Backup",
            Language::Es => "Copia de seguridad",
            Language::De => "Sicherung",
            Language::Ru => "Резервные копии",
            Language::Zh => "备份",
        }
    }

    pub fn backup_row_desc(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "O estado original é salvo antes de cada mudança",
            Language::En => "The original state is saved before each change",
            Language::Es => "Se guarda el estado original antes de cada cambio",
            Language::De => "Vor jeder Änderung wird der Originalzustand gesichert",
            Language::Ru => "Перед каждым изменением сохраняется исходное состояние",
            Language::Zh => "每次改动前都会保存原始状态",
        }
    }

    pub fn shortcuts_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Atalhos de teclado",
            Language::En => "Keyboard shortcuts",
            Language::Es => "Atajos de teclado",
            Language::De => "Tastenkürzel",
            Language::Ru => "Горячие клавиши",
            Language::Zh => "键盘快捷键",
        }
    }

    pub fn shortcut_search(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Buscar",
            Language::En => "Search",
            Language::Es => "Buscar",
            Language::De => "Suchen",
            Language::Ru => "Поиск",
            Language::Zh => "搜索",
        }
    }

    pub fn shortcut_rescan(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Atualizar",
            Language::En => "Refresh",
            Language::Es => "Actualizar",
            Language::De => "Aktualisieren",
            Language::Ru => "Обновить",
            Language::Zh => "刷新",
        }
    }

    pub fn shortcut_undo(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Desfazer última mudança",
            Language::En => "Undo last change",
            Language::Es => "Deshacer último cambio",
            Language::De => "Letzte Änderung rückgängig machen",
            Language::Ru => "Отменить последнее изменение",
            Language::Zh => "撤销上次改动",
        }
    }

    pub fn shortcut_theme(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Trocar tema",
            Language::En => "Switch theme",
            Language::Es => "Cambiar tema",
            Language::De => "Design wechseln",
            Language::Ru => "Сменить тему",
            Language::Zh => "切换主题",
        }
    }

    pub fn shortcut_tabs(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Ir para categoria",
            Language::En => "Go to category",
            Language::Es => "Ir a categoría",
            Language::De => "Kategorie wechseln",
            Language::Ru => "Перейти к разделу",
            Language::Zh => "切换分类",
        }
    }

    pub fn shortcut_settings(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Abrir configurações",
            Language::En => "Open settings",
            Language::Es => "Abrir configuración",
            Language::De => "Einstellungen öffnen",
            Language::Ru => "Открыть настройки",
            Language::Zh => "打开设置",
        }
    }

    pub fn shortcut_escape(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Limpar busca ou fechar janela",
            Language::En => "Clear search or close dialog",
            Language::Es => "Limpiar búsqueda o cerrar ventana",
            Language::De => "Suche leeren oder Dialog schließen",
            Language::Ru => "Очистить поиск или закрыть окно",
            Language::Zh => "清空搜索或关闭弹窗",
        }
    }

    pub fn search_results_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Resultados",
            Language::En => "Results",
            Language::Es => "Resultados",
            Language::De => "Ergebnisse",
            Language::Ru => "Результаты",
            Language::Zh => "搜索结果",
        }
    }

    pub fn search_no_results(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Nada encontrado",
            Language::En => "No results",
            Language::Es => "Sin resultados",
            Language::De => "Keine Ergebnisse",
            Language::Ru => "Ничего не найдено",
            Language::Zh => "没有找到结果",
        }
    }

    pub fn toast_tweak_done(&self, id: TweakId, enabled: bool) -> String {
        let name = self.tweak_title(id);
        match (self.lang, enabled) {
            (Language::PtBr, true) => format!("Aplicado: {}", name),
            (Language::PtBr, false) => format!("Revertido: {}", name),
            (Language::En, true) => format!("Applied: {}", name),
            (Language::En, false) => format!("Reverted: {}", name),
            (Language::Es, true) => format!("Aplicado: {}", name),
            (Language::Es, false) => format!("Revertido: {}", name),
            (Language::De, true) => format!("Angewendet: {}", name),
            (Language::De, false) => format!("Zurückgesetzt: {}", name),
            (Language::Ru, true) => format!("Применено: {}", name),
            (Language::Ru, false) => format!("Отменено: {}", name),
            (Language::Zh, true) => format!("已应用：{}", name),
            (Language::Zh, false) => format!("已还原：{}", name),
        }
    }

    pub fn toast_action_done(&self, action: ActionId, detail: &str) -> String {
        let name = self.action_title(action);
        if detail.is_empty() {
            match self.lang {
                Language::PtBr => format!("Concluído: {}", name),
                Language::En => format!("Done: {}", name),
                Language::Es => format!("Listo: {}", name),
                Language::De => format!("Fertig: {}", name),
                Language::Ru => format!("Готово: {}", name),
                Language::Zh => format!("已完成：{}", name),
            }
        } else {
            format!("{}: {}", name, detail)
        }
    }

    pub fn toast_preset_done(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr => format!("{} otimizações aplicadas", count),
            Language::En => format!("{} optimizations applied", count),
            Language::Es => format!("{} ajustes aplicados", count),
            Language::De => format!("{} Optimierungen angewendet", count),
            Language::Ru => format!("Применено опций: {}", count),
            Language::Zh => format!("已应用 {} 项优化", count),
        }
    }

    pub fn toast_restored_all(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr => format!("{} itens restaurados", count),
            Language::En => format!("{} items restored", count),
            Language::Es => format!("{} elementos restaurados", count),
            Language::De => format!("{} Einträge wiederhergestellt", count),
            Language::Ru => format!("Восстановлено пунктов: {}", count),
            Language::Zh => format!("已还原 {} 项", count),
        }
    }

    pub fn toast_imported(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr => format!("Perfil importado com {} ajustes", count),
            Language::En => format!("Profile imported with {} options", count),
            Language::Es => format!("Perfil importado con {} ajustes", count),
            Language::De => format!("Profil mit {} Optionen importiert", count),
            Language::Ru => format!("Профиль импортирован, опций: {}", count),
            Language::Zh => format!("已导入配置，共 {} 项", count),
        }
    }

    pub fn toast_exported(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Perfil exportado",
            Language::En => "Profile exported",
            Language::Es => "Perfil exportado",
            Language::De => "Profil exportiert",
            Language::Ru => "Профиль экспортирован",
            Language::Zh => "配置已导出",
        }
    }

    pub fn toast_synced(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Verificação concluída",
            Language::En => "Check complete",
            Language::Es => "Comprobación completada",
            Language::De => "Prüfung abgeschlossen",
            Language::Ru => "Проверка завершена",
            Language::Zh => "检查完成",
        }
    }

    pub fn apps_count(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr => format!("{} apps instalados", count),
            Language::En => format!("{} installed apps", count),
            Language::Es => format!("{} aplicaciones instaladas", count),
            Language::De => format!("{} installierte Apps", count),
            Language::Ru => format!("Установлено приложений: {}", count),
            Language::Zh => format!("已安装 {} 个应用", count),
        }
    }

    pub fn apps_loading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Procurando apps instalados",
            Language::En => "Looking for installed apps",
            Language::Es => "Buscando aplicaciones instaladas",
            Language::De => "Installierte Apps werden gesucht",
            Language::Ru => "Поиск установленных приложений",
            Language::Zh => "正在查找已安装的应用",
        }
    }

    pub fn apps_hint(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Use a busca para achar um app pelo nome",
            Language::En => "Use search to find an app by name",
            Language::Es => "Usa la búsqueda para encontrar una aplicación por su nombre",
            Language::De => "Nutzen Sie die Suche, um eine App zu finden",
            Language::Ru => "Найдите приложение через поиск",
            Language::Zh => "使用搜索按名称查找应用",
        }
    }

    pub fn btn_uninstall(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Desinstalar",
            Language::En => "Uninstall",
            Language::Es => "Desinstalar",
            Language::De => "Deinstallieren",
            Language::Ru => "Удалить",
            Language::Zh => "卸载",
        }
    }

    pub fn tag_bloat(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Desnecessário",
            Language::En => "Unneeded",
            Language::Es => "Innecesaria",
            Language::De => "Unnötig",
            Language::Ru => "Лишнее",
            Language::Zh => "不需要",
        }
    }

    pub fn tag_protected(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Protegido",
            Language::En => "Protected",
            Language::Es => "Protegida",
            Language::De => "Geschützt",
            Language::Ru => "Защищено",
            Language::Zh => "受保护",
        }
    }

    pub fn tag_edition_limited(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Limitado nesta edição",
            Language::En => "Limited in this edition",
            Language::Es => "Limitado en esta edición",
            Language::De => "In dieser Edition eingeschränkt",
            Language::Ru => "Ограничено в этом выпуске",
            Language::Zh => "此版本受限",
        }
    }

    pub fn uninstall_title(&self, name: &str) -> String {
        match self.lang {
            Language::PtBr => format!("Desinstalar {}?", name),
            Language::En => format!("Uninstall {}?", name),
            Language::Es => format!("¿Desinstalar {}?", name),
            Language::De => format!("{} deinstallieren?", name),
            Language::Ru => format!("Удалить {}?", name),
            Language::Zh => format!("卸载 {}？", name),
        }
    }

    pub fn uninstall_store_body(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Remove o app da conta atual.",
            Language::En => "Removes the app from the current account.",
            Language::Es => "Quita la aplicación de la cuenta actual.",
            Language::De => "Entfernt die App aus dem aktuellen Konto.",
            Language::Ru => "Удаляет приложение из текущей учётной записи.",
            Language::Zh => "从当前账户移除应用。",
        }
    }

    pub fn uninstall_desktop_body(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "O desinstalador do programa vai abrir. Siga as etapas dele.",
            Language::En => "The program's uninstaller will open. Follow its steps.",
            Language::Es => "Se abrirá el desinstalador del programa. Sigue sus pasos.",
            Language::De => "Das Deinstallationsprogramm wird geöffnet. Folgen Sie den Schritten.",
            Language::Ru => "Откроется программа удаления. Следуйте её шагам.",
            Language::Zh => "将打开该程序的卸载程序。请按其步骤操作。",
        }
    }

    pub fn uninstall_edge_body(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "O Edge será fechado e removido. O WebView2 continua instalado para outros apps funcionarem. Uma atualização grande do Windows pode trazer o Edge de volta.",
            Language::En => "Edge will be closed and removed. WebView2 stays installed so other apps keep working. A major Windows update can bring Edge back.",
            Language::Es => "Edge se cerrará y se quitará. WebView2 sigue instalado para que otras aplicaciones funcionen. Una actualización grande de Windows puede volver a instalar Edge.",
            Language::De => "Edge wird geschlossen und entfernt. WebView2 bleibt installiert, damit andere Apps weiter funktionieren. Ein großes Windows-Update kann Edge zurückbringen.",
            Language::Ru => "Edge будет закрыт и удалён. WebView2 останется, чтобы другие приложения работали. Крупное обновление Windows может вернуть Edge.",
            Language::Zh => "Edge 将被关闭并删除。WebView2 会保留，以便其他应用正常运行。Windows 大版本更新可能会重新装回 Edge。",
        }
    }

    pub fn uninstall_caution(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Outros programas ou o próprio Windows podem precisar dele.",
            Language::En => "Other programs or Windows itself may need it.",
            Language::Es => "Otros programas o el propio Windows pueden necesitarlo.",
            Language::De => "Andere Programme oder Windows selbst benötigen es möglicherweise.",
            Language::Ru => "Оно может быть нужно другим программам или самой Windows.",
            Language::Zh => "其他程序或 Windows 本身可能需要它。",
        }
    }

    pub fn toast_app_removed(&self, name: &str) -> String {
        match self.lang {
            Language::PtBr => format!("{} foi desinstalado", name),
            Language::En => format!("{} was uninstalled", name),
            Language::Es => format!("Se desinstaló {}", name),
            Language::De => format!("{} wurde deinstalliert", name),
            Language::Ru => format!("Удалено: {}", name),
            Language::Zh => format!("已卸载 {}", name),
        }
    }

    pub fn toast_app_kept(&self, name: &str) -> String {
        match self.lang {
            Language::PtBr => format!("{} continua instalado", name),
            Language::En => format!("{} is still installed", name),
            Language::Es => format!("{} sigue instalado", name),
            Language::De => format!("{} ist noch installiert", name),
            Language::Ru => format!("Не удалено: {}", name),
            Language::Zh => format!("{} 仍未卸载", name),
        }
    }

    pub fn drivers_searching(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Procurando drivers",
            Language::En => "Searching for drivers",
            Language::Es => "Buscando controladores",
            Language::De => "Treiber werden gesucht",
            Language::Ru => "Поиск драйверов",
            Language::Zh => "正在查找驱动程序",
        }
    }

    pub fn drivers_progress(&self, done: usize, total: usize) -> String {
        match self.lang {
            Language::PtBr => format!("{} de {} verificações", done, total),
            Language::En => format!("{} of {} checks", done, total),
            Language::Es => format!("{} de {} comprobaciones", done, total),
            Language::De => format!("{} von {} Prüfungen", done, total),
            Language::Ru => format!("Проверено {} из {}", done, total),
            Language::Zh => format!("已检查 {}/{}", done, total),
        }
    }

    pub fn drivers_updates_count(&self, count: usize) -> String {
        match (self.lang, count == 1) {
            (Language::PtBr, true) => "1 atualização disponível".to_string(),
            (Language::PtBr, false) => format!("{} atualizações disponíveis", count),
            (Language::En, true) => "1 update available".to_string(),
            (Language::En, false) => format!("{} updates available", count),
            (Language::Es, true) => "1 actualización disponible".to_string(),
            (Language::Es, false) => format!("{} actualizaciones disponibles", count),
            (Language::De, true) => "1 Update verfügbar".to_string(),
            (Language::De, false) => format!("{} Updates verfügbar", count),
            (Language::Ru, _) => format!("Доступно обновлений: {}", count),
            (Language::Zh, _) => format!("有 {} 个可用更新", count),
        }
    }

    pub fn drivers_devices_checked(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr => format!("{} dispositivos verificados", count),
            Language::En => format!("{} devices checked", count),
            Language::Es => format!("{} dispositivos revisados", count),
            Language::De => format!("{} Geräte geprüft", count),
            Language::Ru => format!("Проверено устройств: {}", count),
            Language::Zh => format!("已检查 {} 个设备", count),
        }
    }

    pub fn drivers_all_current(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Nenhuma atualização encontrada",
            Language::En => "No updates found",
            Language::Es => "No se encontraron actualizaciones",
            Language::De => "Keine Updates gefunden",
            Language::Ru => "Обновления не найдены",
            Language::Zh => "未找到更新",
        }
    }

    pub fn drivers_installing(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Instalando atualizações",
            Language::En => "Installing updates",
            Language::Es => "Instalando actualizaciones",
            Language::De => "Updates werden installiert",
            Language::Ru => "Установка обновлений",
            Language::Zh => "正在安装更新",
        }
    }

    pub fn drivers_search_incomplete(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Busca incompleta",
            Language::En => "Search incomplete",
            Language::Es => "Búsqueda incompleta",
            Language::De => "Suche unvollständig",
            Language::Ru => "Поиск выполнен не полностью",
            Language::Zh => "搜索未完成",
        }
    }

    pub fn drivers_batch_sensitive(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Atualize os drivers marcados com cuidado um por vez",
            Language::En => "Update drivers marked with caution one at a time",
            Language::Es => "Actualiza uno por uno los controladores marcados con precaución",
            Language::De => "Treiber mit Warnhinweis einzeln aktualisieren",
            Language::Ru => "Обновляйте драйверы с предупреждением по одному",
            Language::Zh => "请逐个更新标有注意提示的驱动程序",
        }
    }

    pub fn drivers_reboot_hint(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Reinicie o PC para concluir",
            Language::En => "Restart the PC to finish",
            Language::Es => "Reinicia el PC para terminar",
            Language::De => "Starten Sie den PC neu, um abzuschließen",
            Language::Ru => "Перезагрузите ПК для завершения",
            Language::Zh => "重启电脑以完成",
        }
    }

    pub fn failure(&self, failure: &Failure) -> String {
        let l = self.lang;
        let pick = |pt: &str, en: &str, es: &str, de: &str, ru: &str, zh: &str| {
            match l {
                Language::PtBr => pt,
                Language::En => en,
                Language::Es => es,
                Language::De => de,
                Language::Ru => ru,
                Language::Zh => zh,
            }
            .to_string()
        };
        match failure {
            Failure::Offline => pick(
                "Sem conexão com o servidor",
                "Could not connect to the server",
                "No se pudo conectar con el servidor",
                "Keine Verbindung zum Server",
                "Не удалось подключиться к серверу",
                "无法连接到服务器",
            ),
            Failure::Timeout => pick(
                "Demorou demais e foi interrompido",
                "It took too long and was stopped",
                "Tardó demasiado y se detuvo",
                "Hat zu lange gedauert und wurde abgebrochen",
                "Заняло слишком много времени и было остановлено",
                "耗时过长，已停止",
            ),
            Failure::SecureConnection => pick(
                "Falha na conexão segura. Confira a data e a hora do PC",
                "Secure connection failed. Check the PC date and time",
                "Falló la conexión segura. Revisa la fecha y la hora del PC",
                "Sichere Verbindung fehlgeschlagen. Datum und Uhrzeit des PCs prüfen",
                "Ошибка защищённого соединения. Проверьте дату и время на ПК",
                "安全连接失败，请检查电脑的日期和时间",
            ),
            Failure::Server(code) => match l {
                Language::PtBr => format!("O servidor respondeu com o erro {code}"),
                Language::En => format!("The server returned error {code}"),
                Language::Es => format!("El servidor respondió con el error {code}"),
                Language::De => format!("Der Server meldete Fehler {code}"),
                Language::Ru => format!("Сервер вернул ошибку {code}"),
                Language::Zh => format!("服务器返回错误 {code}"),
            },
            Failure::DownloadIncomplete => pick(
                "O download foi interrompido",
                "The download was interrupted",
                "La descarga se interrumpió",
                "Der Download wurde unterbrochen",
                "Загрузка прервалась",
                "下载中断",
            ),
            Failure::UntrustedSource => pick(
                "O link de download não é de uma fonte oficial",
                "The download link is not from an official source",
                "El enlace de descarga no es de una fuente oficial",
                "Der Downloadlink stammt nicht von einer offiziellen Quelle",
                "Ссылка на загрузку не из официального источника",
                "下载链接不是官方来源",
            ),
            Failure::Disk(detail) => {
                let detail = clean_detail(detail);
                match l {
                    Language::PtBr => format!("Não foi possível gravar no disco: {detail}"),
                    Language::En => format!("Could not write to the disk: {detail}"),
                    Language::Es => format!("No se pudo escribir en el disco: {detail}"),
                    Language::De => format!("Schreiben auf den Datenträger fehlgeschlagen: {detail}"),
                    Language::Ru => format!("Не удалось записать на диск: {detail}"),
                    Language::Zh => format!("无法写入磁盘：{detail}"),
                }
            }
            Failure::Unchecked(count) => match (l, *count == 1) {
                (Language::PtBr, true) => "1 dispositivo não foi verificado a tempo".to_string(),
                (Language::PtBr, false) => format!("{count} dispositivos não foram verificados a tempo"),
                (Language::En, true) => "1 device was not checked in time".to_string(),
                (Language::En, false) => format!("{count} devices were not checked in time"),
                (Language::Es, true) => "1 dispositivo no se revisó a tiempo".to_string(),
                (Language::Es, false) => format!("{count} dispositivos no se revisaron a tiempo"),
                (Language::De, true) => "1 Gerät wurde nicht rechtzeitig geprüft".to_string(),
                (Language::De, false) => format!("{count} Geräte wurden nicht rechtzeitig geprüft"),
                (Language::Ru, _) => format!("Не проверено вовремя устройств: {count}"),
                (Language::Zh, _) => format!("{count} 个设备未能及时检查"),
            },
            Failure::UnexpectedPage => pick(
                "O servidor enviou uma resposta inesperada",
                "The server sent an unexpected response",
                "El servidor envió una respuesta inesperada",
                "Der Server hat unerwartet geantwortet",
                "Сервер вернул неожиданный ответ",
                "服务器返回了意外的响应",
            ),
            Failure::WindowsUpdate(code) if code.is_empty() => pick(
                "O Windows Update não conseguiu concluir a operação",
                "Windows Update could not finish the operation",
                "Windows Update no pudo completar la operación",
                "Windows Update konnte den Vorgang nicht abschließen",
                "Центру обновления Windows не удалось завершить операцию",
                "Windows 更新无法完成此操作",
            ),
            Failure::WindowsUpdate(code) => match l {
                Language::PtBr => format!("O Windows Update retornou o erro {code}"),
                Language::En => format!("Windows Update returned error {code}"),
                Language::Es => format!("Windows Update devolvió el error {code}"),
                Language::De => format!("Windows Update meldete Fehler {code}"),
                Language::Ru => format!("Центр обновления Windows вернул ошибку {code}"),
                Language::Zh => format!("Windows 更新返回错误 {code}"),
            },
            Failure::WindowsUpdateOff => pick(
                "O serviço Windows Update está desativado",
                "The Windows Update service is turned off",
                "El servicio Windows Update está deshabilitado",
                "Der Dienst Windows Update ist deaktiviert",
                "Служба Центра обновления Windows отключена",
                "Windows 更新服务已禁用",
            ),
            Failure::UpdateGone => pick(
                "O Windows Update não oferece mais essa atualização. Busque de novo",
                "Windows Update no longer offers this update. Search again",
                "Windows Update ya no ofrece esta actualización. Busca de nuevo",
                "Windows Update bietet dieses Update nicht mehr an. Erneut suchen",
                "Центр обновления Windows больше не предлагает это обновление. Повторите поиск",
                "Windows 更新不再提供此更新，请重新搜索",
            ),
            Failure::DeviceChanged => pick(
                "O driver do dispositivo mudou desde a busca. Busque de novo",
                "The device driver changed since the search. Search again",
                "El controlador del dispositivo cambió desde la búsqueda. Busca de nuevo",
                "Der Gerätetreiber hat sich seit der Suche geändert. Erneut suchen",
                "Драйвер устройства изменился после поиска. Повторите поиск",
                "搜索后设备驱动程序已更改，请重新搜索",
            ),
            Failure::DeviceGone => pick(
                "O dispositivo não está mais conectado",
                "The device is no longer connected",
                "El dispositivo ya no está conectado",
                "Das Gerät ist nicht mehr verbunden",
                "Устройство больше не подключено",
                "设备已断开连接",
            ),
            Failure::PackageUnavailable => pick(
                "O arquivo do pacote não está disponível para download",
                "The package file is not available for download",
                "El archivo del paquete no está disponible para descargar",
                "Die Paketdatei ist nicht zum Download verfügbar",
                "Файл пакета недоступен для загрузки",
                "无法下载该软件包文件",
            ),
            Failure::PackageMismatch => pick(
                "O pacote não tem um driver compatível com este dispositivo",
                "The package has no driver that fits this device",
                "El paquete no tiene un controlador compatible con este dispositivo",
                "Das Paket enthält keinen passenden Treiber für dieses Gerät",
                "В пакете нет подходящего драйвера для этого устройства",
                "软件包中没有适用于此设备的驱动程序",
            ),
            Failure::BadSignature => pick(
                "A assinatura digital do arquivo não é válida",
                "The file's digital signature is not valid",
                "La firma digital del archivo no es válida",
                "Die digitale Signatur der Datei ist ungültig",
                "Цифровая подпись файла недействительна",
                "文件的数字签名无效",
            ),
            Failure::Tool { name, code, detail } => {
                let detail = clean_detail(detail);
                let head = match l {
                    Language::PtBr => format!("{name} terminou com o código {code}"),
                    Language::En => format!("{name} ended with code {code}"),
                    Language::Es => format!("{name} terminó con el código {code}"),
                    Language::De => format!("{name} wurde mit Code {code} beendet"),
                    Language::Ru => format!("{name} завершился с кодом {code}"),
                    Language::Zh => format!("{name} 已退出，代码 {code}"),
                };
                if detail.is_empty() {
                    head
                } else {
                    format!("{head}: {detail}")
                }
            }
            Failure::Installer(1618) => pick(
                "Outra instalação está em andamento. Tente de novo depois",
                "Another installation is in progress. Try again later",
                "Hay otra instalación en curso. Inténtalo más tarde",
                "Eine andere Installation läuft bereits. Später erneut versuchen",
                "Уже выполняется другая установка. Повторите попытку позже",
                "另一个安装正在进行，请稍后重试",
            ),
            Failure::Installer(code) => match l {
                Language::PtBr => format!("O instalador terminou com o código {code}"),
                Language::En => format!("The installer ended with code {code}"),
                Language::Es => format!("El instalador terminó con el código {code}"),
                Language::De => format!("Das Installationsprogramm wurde mit Code {code} beendet"),
                Language::Ru => format!("Установщик завершился с кодом {code}"),
                Language::Zh => format!("安装程序已退出，代码 {code}"),
            },
            Failure::Windows(detail) => {
                let detail = clean_detail(detail);
                match l {
                    Language::PtBr => format!("O Windows informou um erro: {detail}"),
                    Language::En => format!("Windows reported an error: {detail}"),
                    Language::Es => format!("Windows informó un error: {detail}"),
                    Language::De => format!("Windows meldete einen Fehler: {detail}"),
                    Language::Ru => format!("Windows сообщила об ошибке: {detail}"),
                    Language::Zh => format!("Windows 报告错误：{detail}"),
                }
            }
            Failure::StillOutdated { installed, latest } => match l {
                Language::PtBr => format!("A instalação terminou, mas a versão ainda é {installed}. A mais recente é {latest}"),
                Language::En => format!("Setup finished but the version is still {installed}. The latest is {latest}"),
                Language::Es => format!("La instalación terminó, pero la versión sigue siendo {installed}. La más reciente es {latest}"),
                Language::De => format!("Die Installation ist fertig, aber die Version ist noch {installed}. Die neueste ist {latest}"),
                Language::Ru => format!("Установка завершена, но версия всё ещё {installed}. Последняя версия {latest}"),
                Language::Zh => format!("安装已完成，但版本仍为 {installed}，最新版本为 {latest}"),
            },
            Failure::StillMissing => pick(
                "A instalação terminou, mas o componente continua incompleto",
                "Setup finished but the component is still incomplete",
                "La instalación terminó, pero el componente sigue incompleto",
                "Die Installation ist fertig, aber die Komponente ist noch unvollständig",
                "Установка завершена, но компонент всё ещё неполный",
                "安装已完成，但组件仍不完整",
            ),
            Failure::NoPreviousDriver => pick(
                "Não há um driver anterior salvo para voltar",
                "There is no saved previous driver to go back to",
                "No hay un controlador anterior guardado para volver",
                "Es gibt keinen gespeicherten vorherigen Treiber",
                "Нет сохранённого предыдущего драйвера для отката",
                "没有可回退的已保存旧驱动程序",
            ),
            Failure::RebootPending => pick(
                "Reinicie o PC para concluir a atualização antes de voltar o driver",
                "Restart the PC to finish the update before rolling back",
                "Reinicia el PC para terminar la actualización antes de revertir",
                "Starten Sie den PC neu, um das Update vor dem Zurücksetzen abzuschließen",
                "Перезагрузите ПК, чтобы завершить обновление перед откатом",
                "请先重启电脑完成更新，再回退驱动程序",
            ),
            Failure::Unknown(detail) if !clean_detail(detail).is_empty() => clean_detail(detail),
            Failure::Unknown(_) => pick(
                "Erro desconhecido",
                "Unknown error",
                "Error desconocido",
                "Unbekannter Fehler",
                "Неизвестная ошибка",
                "未知错误",
            ),
        }
    }

    pub fn restore_issue(&self, issue: &RestoreIssue) -> String {
        let text = |pt: &str, en: &str, es: &str, de: &str, ru: &str, zh: &str| {
            match self.lang {
                Language::PtBr => pt,
                Language::En => en,
                Language::Es => es,
                Language::De => de,
                Language::Ru => ru,
                Language::Zh => zh,
            }
            .to_string()
        };
        match issue {
            RestoreIssue::Disabled => text(
                "A Proteção do Sistema está desativada no disco do Windows",
                "System Protection is turned off for the Windows drive",
                "La protección del sistema está desactivada en la unidad de Windows",
                "Der Computerschutz ist für das Windows-Laufwerk deaktiviert",
                "Защита системы отключена для диска Windows",
                "Windows 所在驱动器的系统保护已关闭",
            ),
            RestoreIssue::DisabledByPolicy => text(
                "A Restauração do Sistema foi desativada por uma política do Windows",
                "System Restore is turned off by a Windows policy",
                "Una directiva de Windows desactivó Restaurar sistema",
                "Die Systemwiederherstellung wurde durch eine Windows-Richtlinie deaktiviert",
                "Восстановление системы отключено политикой Windows",
                "系统还原已被 Windows 策略关闭",
            ),
            RestoreIssue::LowDisk => text(
                "Não há espaço livre suficiente para o ponto de restauração",
                "There is not enough free space for the restore point",
                "No hay espacio libre suficiente para el punto de restauración",
                "Nicht genug freier Speicher für den Wiederherstellungspunkt",
                "Недостаточно свободного места для точки восстановления",
                "可用空间不足，无法创建还原点",
            ),
            RestoreIssue::TimedOut => text(
                "O Windows demorou demais para criar o ponto de restauração",
                "Windows took too long to create the restore point",
                "Windows tardó demasiado en crear el punto de restauración",
                "Windows hat zu lange für den Wiederherstellungspunkt gebraucht",
                "Windows слишком долго создавала точку восстановления",
                "Windows 创建还原点耗时过长",
            ),
            RestoreIssue::NotCreated => text(
                "O Windows não registrou o novo ponto de restauração",
                "Windows did not register the new restore point",
                "Windows no registró el nuevo punto de restauración",
                "Windows hat den neuen Wiederherstellungspunkt nicht gespeichert",
                "Windows не сохранила новую точку восстановления",
                "Windows 未保存新的还原点",
            ),
            RestoreIssue::Failed(failure) => self.failure(failure),
        }
    }

    pub fn driver_source(&self, source: DriverSource) -> &'static str {
        match (self.lang, source) {
            (Language::Zh, DriverSource::WindowsUpdate) => "Windows 更新",
            (_, DriverSource::WindowsUpdate) => "Windows Update",
            (_, DriverSource::Nvidia) => "NVIDIA",
            (Language::PtBr, DriverSource::Catalog) => "Catálogo do Microsoft Update",
            (Language::En, DriverSource::Catalog) => "Microsoft Update Catalog",
            (Language::Es, DriverSource::Catalog) => "Catálogo de Microsoft Update",
            (Language::De, DriverSource::Catalog) => "Katalog von Microsoft Update",
            (Language::Ru, DriverSource::Catalog) => "Каталог Центра обновления Майкрософт",
            (Language::Zh, DriverSource::Catalog) => "Microsoft 更新目录",
        }
    }

    pub fn btn_update_all(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Atualizar todos",
            Language::En => "Update all",
            Language::Es => "Actualizar todo",
            Language::De => "Alle aktualisieren",
            Language::Ru => "Обновить все",
            Language::Zh => "全部更新",
        }
    }

    pub fn btn_search_again(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Buscar de novo",
            Language::En => "Search again",
            Language::Es => "Buscar de nuevo",
            Language::De => "Erneut suchen",
            Language::Ru => "Искать снова",
            Language::Zh => "重新搜索",
        }
    }

    pub fn btn_update(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Atualizar",
            Language::En => "Update",
            Language::Es => "Actualizar",
            Language::De => "Aktualisieren",
            Language::Ru => "Обновить",
            Language::Zh => "更新",
        }
    }

    pub fn btn_try_again(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Tentar de novo",
            Language::En => "Try again",
            Language::Es => "Reintentar",
            Language::De => "Erneut versuchen",
            Language::Ru => "Повторить",
            Language::Zh => "重试",
        }
    }

    pub fn btn_install(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Instalar",
            Language::En => "Install",
            Language::Es => "Instalar",
            Language::De => "Installieren",
            Language::Ru => "Установить",
            Language::Zh => "安装",
        }
    }

    pub fn btn_rollback(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Voltar driver anterior",
            Language::En => "Roll back driver",
            Language::Es => "Revertir al controlador anterior",
            Language::De => "Vorheriger Treiber",
            Language::Ru => "Откатить драйвер",
            Language::Zh => "回退驱动程序",
        }
    }

    pub fn btn_rollback_confirm(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Voltar",
            Language::En => "Roll back",
            Language::Es => "Revertir",
            Language::De => "Zurücksetzen",
            Language::Ru => "Откатить",
            Language::Zh => "回退",
        }
    }

    pub fn btn_open_folder(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Abrir pasta",
            Language::En => "Open folder",
            Language::Es => "Abrir carpeta",
            Language::De => "Ordner öffnen",
            Language::Ru => "Открыть папку",
            Language::Zh => "打开文件夹",
        }
    }

    pub fn btn_show(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Mostrar",
            Language::En => "Show",
            Language::Es => "Mostrar",
            Language::De => "Anzeigen",
            Language::Ru => "Показать",
            Language::Zh => "显示",
        }
    }

    pub fn btn_hide(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Ocultar",
            Language::En => "Hide",
            Language::Es => "Ocultar",
            Language::De => "Ausblenden",
            Language::Ru => "Скрыть",
            Language::Zh => "隐藏",
        }
    }

    pub fn btn_continue(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Continuar",
            Language::En => "Continue",
            Language::Es => "Continuar",
            Language::De => "Fortfahren",
            Language::Ru => "Продолжить",
            Language::Zh => "继续",
        }
    }

    pub fn btn_unblock(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Desbloquear",
            Language::En => "Unblock",
            Language::Es => "Desbloquear",
            Language::De => "Sperre aufheben",
            Language::Ru => "Разблокировать",
            Language::Zh => "解除禁用",
        }
    }

    pub fn drivers_wu_blocked_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "O Windows Update está bloqueado",
            Language::En => "Windows Update is blocked",
            Language::Es => "Windows Update está bloqueado",
            Language::De => "Windows Update ist gesperrt",
            Language::Ru => "Windows Update заблокирован",
            Language::Zh => "Windows 更新已禁用",
        }
    }

    pub fn drivers_wu_blocked_desc(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "O Catálogo do Microsoft Update continua sendo consultado.",
            Language::En => "The Microsoft Update Catalog is still searched.",
            Language::Es => "Se sigue consultando el Catálogo de Microsoft Update.",
            Language::De => "Der Microsoft Update-Katalog wird weiterhin durchsucht.",
            Language::Ru => "Каталог Центра обновления Майкрософт по-прежнему проверяется.",
            Language::Zh => "仍会搜索 Microsoft 更新目录。",
        }
    }

    pub fn drivers_updates_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Atualizações",
            Language::En => "Updates",
            Language::Es => "Actualizaciones",
            Language::De => "Updates",
            Language::Ru => "Обновления",
            Language::Zh => "更新",
        }
    }

    pub fn drivers_missing_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Sem driver",
            Language::En => "No driver",
            Language::Es => "Sin controlador",
            Language::De => "Kein Treiber",
            Language::Ru => "Нет драйвера",
            Language::Zh => "没有驱动程序",
        }
    }

    pub fn drivers_history_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Atualizados por aqui",
            Language::En => "Updated here",
            Language::Es => "Actualizados aquí",
            Language::De => "Hier aktualisiert",
            Language::Ru => "Обновлено здесь",
            Language::Zh => "在此更新的驱动程序",
        }
    }

    pub fn drivers_current_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Outros dispositivos",
            Language::En => "Other devices",
            Language::Es => "Otros dispositivos",
            Language::De => "Weitere Geräte",
            Language::Ru => "Другие устройства",
            Language::Zh => "其他设备",
        }
    }

    pub fn components_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Componentes de jogos",
            Language::En => "Game components",
            Language::Es => "Componentes para juegos",
            Language::De => "Spielkomponenten",
            Language::Ru => "Компоненты для игр",
            Language::Zh => "游戏组件",
        }
    }

    pub fn tag_caution(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Cuidado",
            Language::En => "Caution",
            Language::Es => "Precaución",
            Language::De => "Vorsicht",
            Language::Ru => "Осторожно",
            Language::Zh => "注意",
        }
    }

    pub fn tag_problem(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Com problema",
            Language::En => "Problem",
            Language::Es => "Con problema",
            Language::De => "Fehler",
            Language::Ru => "Ошибка",
            Language::Zh => "有问题",
        }
    }

    pub fn label_installed(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Instalado",
            Language::En => "Installed",
            Language::Es => "Instalado",
            Language::De => "Installiert",
            Language::Ru => "Установлен",
            Language::Zh => "已安装",
        }
    }

    pub fn label_available(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Disponível",
            Language::En => "Available",
            Language::Es => "Disponible",
            Language::De => "Verfügbar",
            Language::Ru => "Доступен",
            Language::Zh => "可用",
        }
    }

    pub fn label_before(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Antes",
            Language::En => "Before",
            Language::Es => "Antes",
            Language::De => "Vorher",
            Language::Ru => "Было",
            Language::Zh => "之前",
        }
    }

    pub fn label_now(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Agora",
            Language::En => "Now",
            Language::Es => "Ahora",
            Language::De => "Jetzt",
            Language::Ru => "Сейчас",
            Language::Zh => "现在",
        }
    }

    pub fn label_no_driver(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "nenhum driver",
            Language::En => "no driver",
            Language::Es => "ningún controlador",
            Language::De => "kein Treiber",
            Language::Ru => "нет драйвера",
            Language::Zh => "没有驱动程序",
        }
    }

    pub fn task_queued(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Na fila",
            Language::En => "Queued",
            Language::Es => "En cola",
            Language::De => "Wartet",
            Language::Ru => "В очереди",
            Language::Zh => "排队中",
        }
    }

    pub fn task_preparing(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Preparando",
            Language::En => "Preparing",
            Language::Es => "Preparando",
            Language::De => "Vorbereitung",
            Language::Ru => "Подготовка",
            Language::Zh => "正在准备",
        }
    }

    pub fn task_downloading(&self, percent: Option<u8>) -> String {
        let base = match self.lang {
            Language::PtBr => "Baixando",
            Language::En => "Downloading",
            Language::Es => "Descargando",
            Language::De => "Download",
            Language::Ru => "Загрузка",
            Language::Zh => "正在下载",
        };
        match percent {
            Some(p) => format!("{} {}%", base, p),
            None => base.to_string(),
        }
    }

    pub fn task_installing(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Instalando",
            Language::En => "Installing",
            Language::Es => "Instalando",
            Language::De => "Installation",
            Language::Ru => "Установка",
            Language::Zh => "正在安装",
        }
    }

    pub fn task_done(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Pronto",
            Language::En => "Done",
            Language::Es => "Listo",
            Language::De => "Fertig",
            Language::Ru => "Готово",
            Language::Zh => "完成",
        }
    }

    pub fn task_done_reboot(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Reinicie o PC",
            Language::En => "Restart needed",
            Language::Es => "Reinicia el PC",
            Language::De => "Neustart nötig",
            Language::Ru => "Нужна перезагрузка",
            Language::Zh => "需要重启",
        }
    }

    pub fn task_kept(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "O Windows manteve o driver atual",
            Language::En => "Windows kept the current driver",
            Language::Es => "Windows mantuvo el controlador actual",
            Language::De => "Windows behält den aktuellen Treiber",
            Language::Ru => "Windows оставила текущий драйвер",
            Language::Zh => "Windows 保留了当前驱动程序",
        }
    }

    pub fn task_failed(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Falhou",
            Language::En => "Failed",
            Language::Es => "Falló",
            Language::De => "Fehlgeschlagen",
            Language::Ru => "Ошибка",
            Language::Zh => "失败",
        }
    }

    pub fn drivers_missing_searching(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Procurando um driver",
            Language::En => "Looking for a driver",
            Language::Es => "Buscando un controlador",
            Language::De => "Treiber wird gesucht",
            Language::Ru => "Поиск драйвера",
            Language::Zh => "正在查找驱动程序",
        }
    }

    pub fn drivers_missing_none(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Nenhum driver encontrado",
            Language::En => "No driver found",
            Language::Es => "No se encontró ningún controlador",
            Language::De => "Kein Treiber gefunden",
            Language::Ru => "Драйвер не найден",
            Language::Zh => "未找到驱动程序",
        }
    }

    pub fn backups_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Cópias dos drivers",
            Language::En => "Driver backups",
            Language::Es => "Copias de los controladores",
            Language::De => "Treibersicherungen",
            Language::Ru => "Копии драйверов",
            Language::Zh => "驱动程序备份",
        }
    }

    pub fn backups_desc(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Cópias dos drivers de terceiros feitas antes das atualizações",
            Language::En => "Copies of third-party drivers made before updates",
            Language::Es => "Copias de los controladores de terceros hechas antes de actualizar",
            Language::De => "Sicherungen von Drittanbietertreibern vor der Aktualisierung",
            Language::Ru => "Копии сторонних драйверов, сделанные перед обновлением",
            Language::Zh => "更新前保存的第三方驱动程序副本",
        }
    }

    pub fn components_checking(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Verificando componentes",
            Language::En => "Checking components",
            Language::Es => "Comprobando componentes",
            Language::De => "Komponenten werden geprüft",
            Language::Ru => "Проверка компонентов",
            Language::Zh => "正在检查组件",
        }
    }

    pub fn component_name(&self, id: ComponentId) -> &'static str {
        match (self.lang, id) {
            (Language::PtBr, ComponentId::VcModern) => "Visual C++ 2015 a 2026",
            (Language::En, ComponentId::VcModern) => "Visual C++ 2015 to 2026",
            (Language::Es, ComponentId::VcModern) => "Visual C++ 2015 a 2026",
            (Language::De, ComponentId::VcModern) => "Visual C++ 2015 bis 2026",
            (Language::Ru, ComponentId::VcModern) => "Visual C++ с 2015 по 2026",
            (Language::Zh, ComponentId::VcModern) => "Visual C++ 2015 至 2026",
            (Language::PtBr, ComponentId::VcLegacy) => "Visual C++ 2005 a 2013",
            (Language::En, ComponentId::VcLegacy) => "Visual C++ 2005 to 2013",
            (Language::Es, ComponentId::VcLegacy) => "Visual C++ 2005 a 2013",
            (Language::De, ComponentId::VcLegacy) => "Visual C++ 2005 bis 2013",
            (Language::Ru, ComponentId::VcLegacy) => "Visual C++ с 2005 по 2013",
            (Language::Zh, ComponentId::VcLegacy) => "Visual C++ 2005 至 2013",
            (Language::PtBr, ComponentId::DirectX) => "Bibliotecas antigas do DirectX",
            (Language::En, ComponentId::DirectX) => "Legacy DirectX libraries",
            (Language::Es, ComponentId::DirectX) => "Bibliotecas antiguas de DirectX",
            (Language::De, ComponentId::DirectX) => "Ältere Bibliotheken von DirectX",
            (Language::Ru, ComponentId::DirectX) => "Старые библиотеки DirectX",
            (Language::Zh, ComponentId::DirectX) => "旧版 DirectX 库",
            (_, ComponentId::DotNet) => ".NET Desktop Runtime",
            (_, ComponentId::Xna) => "XNA Framework 4.0",
            (_, ComponentId::OpenAl) => "OpenAL",
            (_, ComponentId::PhysX) => "NVIDIA PhysX",
        }
    }

    pub fn component_desc(&self, id: ComponentId) -> &'static str {
        match (self.lang, id) {
            (Language::PtBr, ComponentId::VcModern) => "Necessário para a maioria dos jogos e programas atuais",
            (Language::En, ComponentId::VcModern) => "Needed by most current games and programs",
            (Language::Es, ComponentId::VcModern) => "Necesario para la mayoría de juegos y programas actuales",
            (Language::De, ComponentId::VcModern) => "Für die meisten aktuellen Spiele und Programme nötig",
            (Language::Ru, ComponentId::VcModern) => "Нужен большинству современных игр и программ",
            (Language::Zh, ComponentId::VcModern) => "大多数新游戏和程序都需要",
            (Language::PtBr, ComponentId::VcLegacy) => "Usado por jogos e programas mais antigos",
            (Language::En, ComponentId::VcLegacy) => "Used by older games and programs",
            (Language::Es, ComponentId::VcLegacy) => "Lo usan juegos y programas más antiguos",
            (Language::De, ComponentId::VcLegacy) => "Wird von älteren Spielen und Programmen genutzt",
            (Language::Ru, ComponentId::VcLegacy) => "Нужен старым играм и программам",
            (Language::Zh, ComponentId::VcLegacy) => "较旧的游戏和程序会用到",
            (Language::PtBr, ComponentId::DirectX) => "Arquivos d3dx e XInput que jogos antigos pedem",
            (Language::En, ComponentId::DirectX) => "d3dx and XInput files that older games ask for",
            (Language::Es, ComponentId::DirectX) => "Archivos d3dx y XInput que piden los juegos antiguos",
            (Language::De, ComponentId::DirectX) => "Dateien wie d3dx und XInput für ältere Spiele",
            (Language::Ru, ComponentId::DirectX) => "Файлы d3dx и XInput для старых игр",
            (Language::Zh, ComponentId::DirectX) => "旧游戏需要的 d3dx 和 XInput 文件",
            (Language::PtBr, ComponentId::DotNet) => "Necessário para programas feitos em .NET",
            (Language::En, ComponentId::DotNet) => "Needed by programs built with .NET",
            (Language::Es, ComponentId::DotNet) => "Necesario para programas hechos con .NET",
            (Language::De, ComponentId::DotNet) => "Für Programme mit .NET nötig",
            (Language::Ru, ComponentId::DotNet) => "Нужен программам на .NET",
            (Language::Zh, ComponentId::DotNet) => "使用 .NET 开发的程序需要",
            (Language::PtBr, ComponentId::Xna) => "Usado por jogos independentes como Terraria",
            (Language::En, ComponentId::Xna) => "Used by indie games like Terraria",
            (Language::Es, ComponentId::Xna) => "Lo usan juegos independientes como Terraria",
            (Language::De, ComponentId::Xna) => "Wird von Spielen wie Terraria genutzt",
            (Language::Ru, ComponentId::Xna) => "Нужен играм вроде Terraria",
            (Language::Zh, ComponentId::Xna) => "Terraria 等独立游戏会用到",
            (Language::PtBr, ComponentId::OpenAl) => "Áudio 3D usado por jogos antigos",
            (Language::En, ComponentId::OpenAl) => "3D audio used by older games",
            (Language::Es, ComponentId::OpenAl) => "Audio 3D que usan juegos antiguos",
            (Language::De, ComponentId::OpenAl) => "Raumklang für ältere Spiele",
            (Language::Ru, ComponentId::OpenAl) => "Объёмный звук для старых игр",
            (Language::Zh, ComponentId::OpenAl) => "旧游戏使用的 3D 音频",
            (Language::PtBr, ComponentId::PhysX) => "Física usada por alguns jogos",
            (Language::En, ComponentId::PhysX) => "Physics used by some games",
            (Language::Es, ComponentId::PhysX) => "Física que usan algunos juegos",
            (Language::De, ComponentId::PhysX) => "Physik für einige Spiele",
            (Language::Ru, ComponentId::PhysX) => "Физика для некоторых игр",
            (Language::Zh, ComponentId::PhysX) => "部分游戏使用的物理效果",
        }
    }

    pub fn component_state(&self, state: &ComponentState) -> String {
        match (self.lang, state) {
            (Language::PtBr, ComponentState::Ready) => "Em dia".to_string(),
            (Language::En, ComponentState::Ready) => "Up to date".to_string(),
            (Language::Es, ComponentState::Ready) => "Al día".to_string(),
            (Language::De, ComponentState::Ready) => "Aktuell".to_string(),
            (Language::Ru, ComponentState::Ready) => "Актуально".to_string(),
            (Language::Zh, ComponentState::Ready) => "最新".to_string(),
            (Language::PtBr, ComponentState::Unverified) => "Versão recente não verificada".to_string(),
            (Language::En, ComponentState::Unverified) => "Latest version unchecked".to_string(),
            (Language::Es, ComponentState::Unverified) => "Última versión sin verificar".to_string(),
            (Language::De, ComponentState::Unverified) => "Aktuelle Version ungeprüft".to_string(),
            (Language::Ru, ComponentState::Unverified) => "Последняя версия не проверена".to_string(),
            (Language::Zh, ComponentState::Unverified) => "最新版本未确认".to_string(),
            (Language::PtBr, ComponentState::Outdated) => "Desatualizado".to_string(),
            (Language::En, ComponentState::Outdated) => "Outdated".to_string(),
            (Language::Es, ComponentState::Outdated) => "Desactualizado".to_string(),
            (Language::De, ComponentState::Outdated) => "Veraltet".to_string(),
            (Language::Ru, ComponentState::Outdated) => "Устарело".to_string(),
            (Language::Zh, ComponentState::Outdated) => "需要更新".to_string(),
            (Language::PtBr, ComponentState::Missing) => "Não instalado".to_string(),
            (Language::En, ComponentState::Missing) => "Not installed".to_string(),
            (Language::Es, ComponentState::Missing) => "No instalado".to_string(),
            (Language::De, ComponentState::Missing) => "Nicht installiert".to_string(),
            (Language::Ru, ComponentState::Missing) => "Не установлено".to_string(),
            (Language::Zh, ComponentState::Missing) => "未安装".to_string(),
            (lang, ComponentState::Partial { installed, total }) => {
                let missing = total.saturating_sub(*installed);
                match lang {
                    Language::PtBr => format!("Faltam {} de {}", missing, total),
                    Language::En => format!("{} of {} missing", missing, total),
                    Language::Es => format!("Faltan {} de {}", missing, total),
                    Language::De => format!("{} von {} fehlen", missing, total),
                    Language::Ru => format!("Не хватает {} из {}", missing, total),
                    Language::Zh => format!("缺少 {}/{}", missing, total),
                }
            }
        }
    }

    pub fn date(&self, date: &DriverDate) -> String {
        match self.lang {
            Language::PtBr | Language::Es => format!("{:02}/{:02}/{}", date.day, date.month, date.year),
            Language::De | Language::Ru => format!("{:02}.{:02}.{}", date.day, date.month, date.year),
            Language::En => format!("{}/{}/{}", date.month, date.day, date.year),
            Language::Zh => format!("{}-{:02}-{:02}", date.year, date.month, date.day),
        }
    }

    pub fn drivers_sensitive_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Atualizar drivers sensíveis?",
            Language::En => "Update sensitive drivers?",
            Language::Es => "¿Actualizar controladores sensibles?",
            Language::De => "Sensible Treiber aktualisieren?",
            Language::Ru => "Обновить важные драйверы?",
            Language::Zh => "更新关键驱动程序？",
        }
    }

    pub fn drivers_sensitive_body(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Drivers de vídeo, chipset, armazenamento e áudio de notebook afetam funções importantes. A tela pode piscar e o Windows pode pedir para reiniciar.",
            Language::En => "Graphics, chipset, storage and laptop audio drivers affect important functions. The screen may flicker and Windows may ask you to restart.",
            Language::Es => "Los controladores de vídeo, chipset, almacenamiento y audio del portátil afectan funciones importantes. La pantalla puede parpadear y Windows puede pedirte que reinicies.",
            Language::De => "Treiber für Grafik, Chipsatz, Speicher und Notebook-Audio betreffen wichtige Funktionen. Der Bildschirm kann flackern und Windows kann einen Neustart verlangen.",
            Language::Ru => "Драйверы видео, чипсета, накопителей и звука ноутбука влияют на важные функции. Экран может мигать, а Windows может запросить перезагрузку.",
            Language::Zh => "显卡、芯片组、存储和笔记本音频驱动影响重要功能。屏幕可能闪烁，Windows 也可能要求重启。",
        }
    }

    pub fn drivers_restore_failed_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Ponto de restauração não criado",
            Language::En => "Restore point not created",
            Language::Es => "No se creó el punto de restauración",
            Language::De => "Wiederherstellungspunkt nicht erstellt",
            Language::Ru => "Точка восстановления не создана",
            Language::Zh => "未创建还原点",
        }
    }

    pub fn drivers_restore_failed_body(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "O Windows não conseguiu criar o ponto de restauração. Os drivers de terceiros ainda serão copiados. Continuar mesmo assim?",
            Language::En => "Windows could not create the restore point. Third-party drivers will still be backed up. Continue anyway?",
            Language::Es => "Windows no pudo crear el punto de restauración. Se seguirá haciendo una copia de los controladores de terceros. ¿Continuar de todos modos?",
            Language::De => "Windows konnte keinen Wiederherstellungspunkt erstellen. Drittanbietertreiber werden weiterhin gesichert. Trotzdem fortfahren?",
            Language::Ru => "Windows не удалось создать точку восстановления. Копии сторонних драйверов всё равно будут сохранены. Продолжить?",
            Language::Zh => "Windows 无法创建还原点。第三方驱动程序仍会备份。是否继续？",
        }
    }

    pub fn drivers_rollback_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Voltar driver anterior?",
            Language::En => "Roll back driver?",
            Language::Es => "¿Revertir al controlador anterior?",
            Language::De => "Vorherigen Treiber wiederherstellen?",
            Language::Ru => "Откатить драйвер?",
            Language::Zh => "回退驱动程序？",
        }
    }

    pub fn drivers_rollback_body(&self, name: &str, version: &str) -> String {
        match self.lang {
            Language::PtBr => format!("{} volta a usar o driver {}. O PC pode pedir para reiniciar.", name, version),
            Language::En => format!("{} goes back to driver {}. The PC may ask to restart.", name, version),
            Language::Es => format!("{} vuelve a usar el controlador {}. El PC puede pedir reiniciar.", name, version),
            Language::De => format!("{} nutzt wieder Treiber {}. Der PC kann einen Neustart verlangen.", name, version),
            Language::Ru => format!("{} вернётся к драйверу {}. ПК может попросить перезагрузку.", name, version),
            Language::Zh => format!("{} 将恢复使用驱动程序 {}。电脑可能会要求重启。", name, version),
        }
    }

    pub fn toast_drivers_done(&self, reboot: bool) -> &'static str {
        match (self.lang, reboot) {
            (Language::PtBr, false) => "Pronto",
            (Language::PtBr, true) => "Pronto. Reinicie o PC para concluir",
            (Language::En, false) => "Done",
            (Language::En, true) => "Done. Restart the PC to finish",
            (Language::Es, false) => "Listo",
            (Language::Es, true) => "Listo. Reinicia el PC para terminar",
            (Language::De, false) => "Fertig",
            (Language::De, true) => "Fertig. Starten Sie den PC neu, um abzuschließen",
            (Language::Ru, false) => "Готово",
            (Language::Ru, true) => "Готово. Перезагрузите ПК для завершения",
            (Language::Zh, false) => "完成",
            (Language::Zh, true) => "完成。请重启电脑以完成",
        }
    }

    pub fn toast_drivers_history_failed(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "O histórico de drivers não foi salvo",
            Language::En => "The driver history was not saved",
            Language::Es => "No se guardó el historial de controladores",
            Language::De => "Der Treiberverlauf wurde nicht gespeichert",
            Language::Ru => "Журнал драйверов не сохранён",
            Language::Zh => "未能保存驱动程序历史记录",
        }
    }

    pub fn toast_close_blocked_installing(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Aguarde a instalação terminar para fechar",
            Language::En => "Wait for the installation to finish before closing",
            Language::Es => "Espera a que termine la instalación para cerrar",
            Language::De => "Warten Sie, bis die Installation abgeschlossen ist",
            Language::Ru => "Дождитесь завершения установки, чтобы закрыть",
            Language::Zh => "请等待安装完成后再关闭",
        }
    }

    pub fn toast_drivers_failed(&self, count: usize) -> String {
        match (self.lang, count == 1) {
            (Language::PtBr, true) => "1 item não foi instalado".to_string(),
            (Language::PtBr, false) => format!("{} itens não foram instalados", count),
            (Language::En, true) => "1 item was not installed".to_string(),
            (Language::En, false) => format!("{} items were not installed", count),
            (Language::Es, true) => "1 elemento no se instaló".to_string(),
            (Language::Es, false) => format!("{} elementos no se instalaron", count),
            (Language::De, true) => "1 Element wurde nicht installiert".to_string(),
            (Language::De, false) => format!("{} Elemente wurden nicht installiert", count),
            (Language::Ru, _) => format!("Не установлено: {}", count),
            (Language::Zh, _) => format!("{} 项未安装", count),
        }
    }
}

fn clean_detail(detail: &str) -> String {
    let line = detail
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    let line = match line.rfind(" (os error ") {
        Some(position) if line.ends_with(')') => &line[..position],
        _ => line,
    };
    line.trim_end_matches('.').trim().chars().take(160).collect()
}
