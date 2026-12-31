use crate::tweaks::apps::UninstallError;
use crate::tweaks::debloat::{AppxError, AppxPackageStatus, AppxScope, OneDriveIssue};
use crate::tweaks::startup::StartupError;
use crate::tweaks::drivers::{DriverDate, DriverSource, Failure, RestoreIssue};
use crate::tweaks::runtimes::{ComponentId, ComponentState};
use crate::tweaks::{
    ActionId, ActionIssue, Category, PresetKind, RiskLevel, TweakId, TweakIssue, TweakStatus,
};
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
            Language::Es => "Copilot se quitará de las cuentas de este PC. Al restaurar las directivas podrás reinstalarlo desde Microsoft Store.",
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
            Language::PtBr => "Controle os programas que iniciam junto com o Windows",
            Language::En => "Control which programs start with Windows",
            Language::Es => "Controla qué programas se inician con Windows",
            Language::De => "Legen Sie fest, welche Programme mit Windows starten",
            Language::Ru => "Управляйте программами, которые запускаются вместе с Windows",
            Language::Zh => "管理随 Windows 启动的程序",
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
            Language::Zh => "选择要移除的应用。默认只从当前账户移除。",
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

    pub fn factory_other_accounts(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Só em outras contas",
            Language::En => "Only on other accounts",
            Language::Es => "Solo en otras cuentas",
            Language::De => "Nur in anderen Konten",
            Language::Ru => "Только в других учётных записях",
            Language::Zh => "仅在其他账户中",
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
            (Language::PtBr, Category::DebloatUi) => "Interface",
            (Language::PtBr, Category::Performance) => "Desempenho",
            (Language::PtBr, Category::Maintenance) => "Limpeza",
            (Language::PtBr, Category::Network) => "Rede",
            (Language::PtBr, Category::Apps) => "Aplicativos",
            (Language::PtBr, Category::Drivers) => "Drivers",
            (Language::PtBr, Category::Defender) => "Segurança",
            (Language::PtBr, Category::History) => "Histórico",

            (Language::En, Category::Overview) => "Home",
            (Language::En, Category::AiCopilot) => "AI and Copilot",
            (Language::En, Category::WindowsUpdate) => "Windows Update",
            (Language::En, Category::Privacy) => "Privacy",
            (Language::En, Category::DebloatUi) => "Interface",
            (Language::En, Category::Performance) => "Performance",
            (Language::En, Category::Maintenance) => "Cleanup",
            (Language::En, Category::Network) => "Network",
            (Language::En, Category::Apps) => "Installed apps",
            (Language::En, Category::Drivers) => "Drivers",
            (Language::En, Category::Defender) => "Security",
            (Language::En, Category::History) => "History",

            (Language::Es, Category::Overview) => "Inicio",
            (Language::Es, Category::AiCopilot) => "IA y Copilot",
            (Language::Es, Category::WindowsUpdate) => "Windows Update",
            (Language::Es, Category::Privacy) => "Privacidad",
            (Language::Es, Category::DebloatUi) => "Interfaz",
            (Language::Es, Category::Performance) => "Rendimiento",
            (Language::Es, Category::Maintenance) => "Limpieza",
            (Language::Es, Category::Network) => "Red",
            (Language::Es, Category::Apps) => "Aplicaciones",
            (Language::Es, Category::Drivers) => "Controladores",
            (Language::Es, Category::Defender) => "Seguridad",
            (Language::Es, Category::History) => "Historial",

            (Language::De, Category::Overview) => "Start",
            (Language::De, Category::AiCopilot) => "KI und Copilot",
            (Language::De, Category::WindowsUpdate) => "Windows Update",
            (Language::De, Category::Privacy) => "Datenschutz",
            (Language::De, Category::DebloatUi) => "Oberfläche",
            (Language::De, Category::Performance) => "Leistung",
            (Language::De, Category::Maintenance) => "Bereinigung",
            (Language::De, Category::Network) => "Netzwerk",
            (Language::De, Category::Apps) => "Installierte Apps",
            (Language::De, Category::Drivers) => "Treiber",
            (Language::De, Category::Defender) => "Sicherheit",
            (Language::De, Category::History) => "Verlauf",

            (Language::Ru, Category::Overview) => "Главная",
            (Language::Ru, Category::AiCopilot) => "ИИ и Copilot",
            (Language::Ru, Category::WindowsUpdate) => "Обновления",
            (Language::Ru, Category::Privacy) => "Приватность",
            (Language::Ru, Category::DebloatUi) => "Интерфейс",
            (Language::Ru, Category::Performance) => "Производительность",
            (Language::Ru, Category::Maintenance) => "Очистка",
            (Language::Ru, Category::Network) => "Сеть",
            (Language::Ru, Category::Apps) => "Приложения",
            (Language::Ru, Category::Drivers) => "Драйверы",
            (Language::Ru, Category::Defender) => "Безопасность",
            (Language::Ru, Category::History) => "История",

            (Language::Zh, Category::Overview) => "主页",
            (Language::Zh, Category::AiCopilot) => "AI 与 Copilot",
            (Language::Zh, Category::WindowsUpdate) => "Windows 更新",
            (Language::Zh, Category::Privacy) => "隐私",
            (Language::Zh, Category::DebloatUi) => "界面",
            (Language::Zh, Category::Performance) => "性能",
            (Language::Zh, Category::Maintenance) => "清理",
            (Language::Zh, Category::Network) => "网络",
            (Language::Zh, Category::Apps) => "已安装应用",
            (Language::Zh, Category::Drivers) => "驱动程序",
            (Language::Zh, Category::Defender) => "安全",
            (Language::Zh, Category::History) => "历史记录",
        }
    }

    pub fn quick_actions(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Ações rápidas",
            Language::En => "Quick actions",
            Language::Es => "Acciones rápidas",
            Language::De => "Schnellaktionen",
            Language::Ru => "Быстрые действия",
            Language::Zh => "快捷操作",
        }
    }

    pub fn overview(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Visão geral",
            Language::En => "Overview",
            Language::Es => "Resumen",
            Language::De => "Übersicht",
            Language::Ru => "Обзор",
            Language::Zh => "概览",
        }
    }

    pub fn security_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Segurança do Windows",
            Language::En => "Windows Security",
            Language::Es => "Seguridad de Windows",
            Language::De => "Windows-Sicherheit",
            Language::Ru => "Безопасность Windows",
            Language::Zh => "Windows 安全中心",
        }
    }

    pub fn security_open(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Abrir Segurança do Windows",
            Language::En => "Open Windows Security",
            Language::Es => "Abrir Seguridad de Windows",
            Language::De => "Windows-Sicherheit öffnen",
            Language::Ru => "Открыть «Безопасность Windows»",
            Language::Zh => "打开 Windows 安全中心",
        }
    }

    pub fn security_unavailable(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Não foi possível abrir a Segurança do Windows.",
            Language::En => "Could not open Windows Security.",
            Language::Es => "No se pudo abrir Seguridad de Windows.",
            Language::De => "Windows-Sicherheit konnte nicht geöffnet werden.",
            Language::Ru => "Не удалось открыть приложение безопасности.",
            Language::Zh => "无法打开 Windows 安全中心。",
        }
    }

    pub fn security_note(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Consulte o estado do Microsoft Defender. Altere as proteções na Segurança do Windows.",
            Language::En => "Review Microsoft Defender status. Manage protection in Windows Security.",
            Language::Es => "Consulta el estado de Microsoft Defender. Cambia la protección en Seguridad de Windows.",
            Language::De => "Hier sehen Sie den Status von Microsoft Defender. Ändern Sie den Schutz in Windows-Sicherheit.",
            Language::Ru => "Здесь показано состояние Microsoft Defender. Настройки доступны в разделе «Безопасность Windows».",
            Language::Zh => "查看 Microsoft Defender 状态。请在 Windows 安全中心管理防护。",
        }
    }

    pub fn security_realtime(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Proteção em tempo real",
            Language::En => "Real-time protection",
            Language::Es => "Protección en tiempo real",
            Language::De => "Echtzeitschutz",
            Language::Ru => "Защита в реальном времени",
            Language::Zh => "实时保护",
        }
    }

    pub fn security_tamper(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Proteção contra adulteração",
            Language::En => "Tamper protection",
            Language::Es => "Protección contra alteraciones",
            Language::De => "Manipulationsschutz",
            Language::Ru => "Защита от подделки",
            Language::Zh => "篡改防护",
        }
    }

    pub fn defender_partial_tag(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Remoção parcial",
            Language::En => "Partly removed",
            Language::Es => "Eliminación parcial",
            Language::De => "Teilweise entfernt",
            Language::Ru => "Удалено частично",
            Language::Zh => "已部分移除",
        }
    }

    pub fn remove_defender_warning_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Remover o Windows Defender?",
            Language::En => "Remove Windows Defender?",
            Language::Es => "¿Quitar Windows Defender?",
            Language::De => "Windows Defender entfernen?",
            Language::Ru => "Удалить Windows Defender?",
            Language::Zh => "移除 Windows Defender？",
        }
    }

    pub fn remove_defender_warning_body(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Os arquivos, serviços, drivers e tarefas do Defender serão removidos, e a Segurança do Windows para de alertar. O PC fica sem antivírus. Reinicie o PC para concluir. O botão de desfazer restaura tudo enquanto o backup existir.",
            Language::En => "Defender files, services, drivers and tasks will be removed, and Windows Security stops alerting. The PC has no antivirus. Restart the PC to finish. The undo button restores everything while the backup exists.",
            Language::Es => "Se quitarán los archivos, servicios, controladores y tareas de Defender, y Seguridad de Windows deja de avisar. El PC queda sin antivirus. Reinicia el PC para terminar. El botón de deshacer lo restaura todo mientras exista la copia de seguridad.",
            Language::De => "Dateien, Dienste, Treiber und Aufgaben von Defender werden entfernt und die Windows-Sicherheit warnt nicht mehr. Der PC hat keinen Virenschutz. Starten Sie den PC neu, um abzuschließen. Die Schaltfläche zum Rückgängigmachen stellt alles wieder her, solange die Sicherung vorhanden ist.",
            Language::Ru => "Файлы, службы, драйверы и задачи Defender будут удалены, а Безопасность Windows перестанет предупреждать. ПК останется без антивируса. Перезагрузите ПК для завершения. Кнопка отмены восстановит всё, пока существует резервная копия.",
            Language::Zh => "将移除 Defender 的文件、服务、驱动和计划任务，Windows 安全中心不再发出警报。电脑将没有防病毒保护。重启电脑即可完成。只要备份还在，撤销按钮就能恢复全部内容。",
        }
    }

    pub fn enabled(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Ativado",
            Language::En => "On",
            Language::Es => "Activado",
            Language::De => "Ein",
            Language::Ru => "Включено",
            Language::Zh => "已开启",
        }
    }

    pub fn disabled(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Desativado",
            Language::En => "Off",
            Language::Es => "Desactivado",
            Language::De => "Aus",
            Language::Ru => "Выключено",
            Language::Zh => "已关闭",
        }
    }

    pub fn unknown(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Indisponível",
            Language::En => "Unavailable",
            Language::Es => "No disponible",
            Language::De => "Nicht verfügbar",
            Language::Ru => "Недоступно",
            Language::Zh => "不可用",
        }
    }

    pub fn settings_failed(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Não foi possível salvar suas preferências.",
            Language::En => "Could not save your preferences.",
            Language::Es => "No se pudieron guardar tus preferencias.",
            Language::De => "Einstellungen konnten nicht gespeichert werden.",
            Language::Ru => "Не удалось сохранить настройки.",
            Language::Zh => "无法保存偏好设置。",
        }
    }

    pub fn backup_failed(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Não foi possível ler o backup. O arquivo original foi preservado.",
            Language::En => "Unable to read the backup. The original file was preserved.",
            Language::Es => "No se pudo leer la copia. Se conservó el archivo original.",
            Language::De => "Die Sicherung konnte nicht gelesen werden. Die Originaldatei bleibt erhalten.",
            Language::Ru => "Резервную копию не удалось прочитать. Исходный файл сохранён.",
            Language::Zh => "无法读取备份。原始文件已保留。",
        }
    }

    pub fn backup_legacy(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Backups de opções antigas serão preservados sem alterar o Windows.",
            Language::En => "Backups of older options will be kept without changing Windows.",
            Language::Es => "Las copias de opciones antiguas se conservarán sin cambiar Windows.",
            Language::De => "Sicherungen älterer Optionen bleiben ohne Änderungen an Windows erhalten.",
            Language::Ru => "Копии старых параметров будут сохранены без изменений в Windows.",
            Language::Zh => "旧选项的备份会保留，不会更改 Windows。",
        }
    }

    pub fn history_clear(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Limpar histórico",
            Language::En => "Clear history",
            Language::Es => "Borrar historial",
            Language::De => "Verlauf löschen",
            Language::Ru => "Очистить историю",
            Language::Zh => "清空历史记录",
        }
    }

    pub fn history_clear_body(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Apagar os registros deste PC? Seus backups e ajustes serão mantidos.",
            Language::En => "Delete the activity records on this PC? Backups and settings will be kept.",
            Language::Es => "¿Borrar los registros de este PC? Tus copias y ajustes se conservarán.",
            Language::De => "Verlauf auf diesem PC löschen? Sicherungen und Einstellungen bleiben erhalten.",
            Language::Ru => "Удалить записи на этом ПК? Резервные копии и настройки сохранятся.",
            Language::Zh => "要删除此电脑上的记录吗？备份和设置会保留。",
        }
    }

    pub fn history_note(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Últimas 100 ações neste PC",
            Language::En => "Last 100 actions on this PC",
            Language::Es => "Últimas 100 acciones en este PC",
            Language::De => "Letzte 100 Aktionen auf diesem PC",
            Language::Ru => "Последние 100 действий на этом ПК",
            Language::Zh => "此电脑上的最近 100 条操作",
        }
    }

    pub fn history_empty(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Suas ações vão aparecer aqui.",
            Language::En => "Your actions will appear here.",
            Language::Es => "Tus acciones aparecerán aquí.",
            Language::De => "Ihre Aktionen werden hier angezeigt.",
            Language::Ru => "Здесь будут показаны ваши действия.",
            Language::Zh => "你的操作将显示在这里。",
        }
    }

    pub fn history_failed(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "O histórico local está indisponível. Alguns eventos podem estar ausentes.",
            Language::En => "Local history is unavailable. Some events may be missing.",
            Language::Es => "El historial local no está disponible. Pueden faltar eventos.",
            Language::De => "Der lokale Verlauf ist nicht verfügbar. Es können Einträge fehlen.",
            Language::Ru => "Локальная история недоступна. Некоторые записи могут отсутствовать.",
            Language::Zh => "本地历史记录不可用。部分记录可能缺失。",
        }
    }

    pub fn unconfirmed(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Sem confirmação",
            Language::En => "Unconfirmed",
            Language::Es => "Sin confirmar",
            Language::De => "Nicht bestätigt",
            Language::Ru => "Не подтверждено",
            Language::Zh => "未确认",
        }
    }

    pub fn cancelled(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Cancelado",
            Language::En => "Cancelled",
            Language::Es => "Cancelado",
            Language::De => "Abgebrochen",
            Language::Ru => "Отменено",
            Language::Zh => "已取消",
        }
    }

    pub fn filter_apps(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Filtrar nesta lista",
            Language::En => "Filter this list",
            Language::Es => "Filtrar esta lista",
            Language::De => "Diese Liste filtern",
            Language::Ru => "Фильтр списка",
            Language::Zh => "筛选此列表",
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
            (Language::PtBr, PresetKind::EssentialSafe) => "Reduz anúncios e remove o Copilot.",
            (Language::PtBr, PresetKind::LowEndPc) => "Limita apps em segundo plano e desativa a hibernação.",
            (Language::PtBr, PresetKind::Gamer) => "Ativa o Modo de Jogo e prioriza o desempenho.",

            (Language::En, PresetKind::EssentialSafe) => "Reduces ads and removes Copilot.",
            (Language::En, PresetKind::LowEndPc) => "Limits background apps and turns off hibernation.",
            (Language::En, PresetKind::Gamer) => "Enables Game Mode and prioritizes performance.",

            (Language::Es, PresetKind::EssentialSafe) => "Reduce anuncios y elimina Copilot.",
            (Language::Es, PresetKind::LowEndPc) => "Limita apps en segundo plano y desactiva la hibernación.",
            (Language::Es, PresetKind::Gamer) => "Activa el modo Juego y prioriza el rendimiento.",

            (Language::De, PresetKind::EssentialSafe) => "Weniger Werbung und kein Copilot.",
            (Language::De, PresetKind::LowEndPc) => "Begrenzt Hintergrund-Apps und deaktiviert den Ruhezustand.",
            (Language::De, PresetKind::Gamer) => "Aktiviert den Spielmodus und priorisiert Leistung.",

            (Language::Ru, PresetKind::EssentialSafe) => "Меньше рекламы и без Copilot.",
            (Language::Ru, PresetKind::LowEndPc) => "Ограничивает фоновые приложения и отключает гибернацию.",
            (Language::Ru, PresetKind::Gamer) => "Включает игровой режим и повышает приоритет быстродействия.",

            (Language::Zh, PresetKind::EssentialSafe) => "减少广告并移除 Copilot。",
            (Language::Zh, PresetKind::LowEndPc) => "限制后台应用并关闭休眠。",
            (Language::Zh, PresetKind::Gamer) => "开启游戏模式，优先保证性能。",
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
            (Language::Zh, TweakId::ExplorerThisPc) => "文件资源管理器默认打开此电脑",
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
            (Language::PtBr, TweakId::RemoveDefenderFull) => "Remover o Windows Defender",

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
            (Language::En, TweakId::RemoveDefenderFull) => "Remove Windows Defender",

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
            (Language::Es, TweakId::RemoveDefenderFull) => "Quitar Windows Defender",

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
            (Language::De, TweakId::RemoveDefenderFull) => "Windows Defender entfernen",

            (Language::Ru, TweakId::RemoveCopilot) => "Удалить Copilot",
            (Language::Ru, TweakId::DisableRecall) => "Отключить Recall",
            (Language::Ru, TweakId::DisableClickToDo) => "Отключить Click to Do",
            (Language::Ru, TweakId::DisableEdgeCopilot) => "Убрать Copilot из Edge",
            (Language::Ru, TweakId::UpdatesSafePause) => "Приостановить автообновления",
            (Language::Ru, TweakId::UpdatesFullBlock) => "Заблокировать Центр обновления Windows",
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
            (Language::Ru, TweakId::RemoveDefenderFull) => "Удалить Windows Defender",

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
            (Language::Zh, TweakId::RemoveDefenderFull) => "移除 Windows Defender",
        }
    }

    pub fn tweak_desc(&self, id: TweakId) -> &'static str {
        match (self.lang, id) {
            (Language::PtBr, TweakId::DisableSetupPrompts) => "Oculta lembretes para concluir a configuração e telas de boas-vindas depois de atualizações",
            (Language::En, TweakId::DisableSetupPrompts) => "Hides finish-setup reminders and welcome screens after updates",
            (Language::Es, TweakId::DisableSetupPrompts) => "Oculta los recordatorios de configuración y las pantallas de bienvenida tras las actualizaciones",
            (Language::De, TweakId::DisableSetupPrompts) => "Blendet Einrichtungserinnerungen und Willkommensseiten nach Updates aus",
            (Language::Ru, TweakId::DisableSetupPrompts) => "Скрывает напоминания о завершении настройки и экраны приветствия после обновлений",
            (Language::Zh, TweakId::DisableSetupPrompts) => "隐藏更新后的设置提醒和欢迎屏幕",
            (Language::PtBr, TweakId::ShowFileExtensions) => "Exibe extensões como .exe, .pdf e .zip no Explorador",
            (Language::En, TweakId::ShowFileExtensions) => "Shows extensions such as .exe, .pdf and .zip in File Explorer",
            (Language::Es, TweakId::ShowFileExtensions) => "Muestra extensiones como .exe, .pdf y .zip en el Explorador",
            (Language::De, TweakId::ShowFileExtensions) => "Zeigt Erweiterungen wie .exe, .pdf und .zip im Explorer an",
            (Language::Ru, TweakId::ShowFileExtensions) => "Показывает в Проводнике расширения .exe, .pdf, .zip и другие",
            (Language::Zh, TweakId::ShowFileExtensions) => "在文件资源管理器中显示 .exe、.pdf 和 .zip 等扩展名",
            (Language::PtBr, TweakId::ExplorerThisPc) => "Mostra suas unidades ao abrir uma nova janela do Explorador",
            (Language::En, TweakId::ExplorerThisPc) => "Shows your drives when you open a new File Explorer window",
            (Language::Es, TweakId::ExplorerThisPc) => "Muestra tus unidades al abrir una ventana nueva del Explorador",
            (Language::De, TweakId::ExplorerThisPc) => "Zeigt beim Öffnen eines neuen Explorer-Fensters die Laufwerke an",
            (Language::Ru, TweakId::ExplorerThisPc) => "Показывает диски в новом окне Проводника",
            (Language::Zh, TweakId::ExplorerThisPc) => "新建文件资源管理器窗口时显示驱动器",
            (Language::PtBr, TweakId::TaskbarEndTask) => "Adiciona ao menu do botão direito a opção de fechar um app à força",
            (Language::En, TweakId::TaskbarEndTask) => "Adds an option to force-close apps to the right-click menu",
            (Language::Es, TweakId::TaskbarEndTask) => "Añade al menú contextual la opción de forzar el cierre de aplicaciones",
            (Language::De, TweakId::TaskbarEndTask) => "Ergänzt das Kontextmenü um eine Option zum erzwungenen Schließen von Apps",
            (Language::Ru, TweakId::TaskbarEndTask) => "Добавляет в контекстное меню принудительное закрытие приложений",
            (Language::Zh, TweakId::TaskbarEndTask) => "在右键菜单中添加强制关闭应用的选项",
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
            (Language::Ru, TweakId::ExcludeUpdateDrivers) => "Исключает драйверы из обновлений качества Windows. Доступно начиная с выпуска Pro.",
            (Language::Zh, TweakId::ExcludeUpdateDrivers) => "Windows 质量更新将排除驱动程序。适用于专业版及受支持的企业版本。",
            (Language::PtBr, TweakId::DeferFeatureUpdates) => "Adia atualizações de versão. Correções de segurança seguem a configuração atual.",
            (Language::En, TweakId::DeferFeatureUpdates) => "Defers feature updates. Security fixes follow your current settings.",
            (Language::Es, TweakId::DeferFeatureUpdates) => "Aplaza las actualizaciones de versión. Las correcciones de seguridad siguen la configuración actual.",
            (Language::De, TweakId::DeferFeatureUpdates) => "Verschiebt Funktionsupdates. Sicherheitsupdates folgen den aktuellen Einstellungen.",
            (Language::Ru, TweakId::DeferFeatureUpdates) => "Откладывает новые версии Windows. Исправления безопасности следуют текущим настройкам.",
            (Language::Zh, TweakId::DeferFeatureUpdates) => "推迟 Windows 版本更新。安全补丁遵循当前设置。",
            (Language::PtBr, TweakId::RemoveCopilot) => "Desinstala o Copilot e impede que ele volte",
            (Language::PtBr, TweakId::DisableRecall) => "Impede que o Windows salve capturas da sua tela",
            (Language::PtBr, TweakId::DisableClickToDo) => "Desliga as ações de IA sobre o que está na tela",
            (Language::PtBr, TweakId::DisableEdgeCopilot) => "Esconde o botão e a barra lateral do Copilot no Edge",
            (Language::PtBr, TweakId::UpdatesSafePause) => "Mantém a pausa de até dez anos ativa até você desfazer",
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
            (Language::PtBr, TweakId::RemoveDefenderFull) => "Apaga o Windows Defender do PC: arquivos, serviços, drivers e tarefas",

            (Language::En, TweakId::RemoveCopilot) => "Uninstalls Copilot and keeps it from coming back",
            (Language::En, TweakId::DisableRecall) => "Stops Windows from saving snapshots of your screen",
            (Language::En, TweakId::DisableClickToDo) => "Turns off AI actions on what's on your screen",
            (Language::En, TweakId::DisableEdgeCopilot) => "Hides the Copilot button and sidebar in Edge",
            (Language::En, TweakId::UpdatesSafePause) => "Keeps the ten-year pause active until you undo it",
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
            (Language::En, TweakId::RemoveDefenderFull) => "Wipes Windows Defender from the PC: files, services, drivers and tasks",

            (Language::Es, TweakId::RemoveCopilot) => "Desinstala Copilot y evita que vuelva",
            (Language::Es, TweakId::DisableRecall) => "Evita que Windows guarde capturas de tu pantalla",
            (Language::Es, TweakId::DisableClickToDo) => "Apaga las acciones de IA sobre lo que ves en pantalla",
            (Language::Es, TweakId::DisableEdgeCopilot) => "Oculta el botón y la barra lateral de Copilot en Edge",
            (Language::Es, TweakId::UpdatesSafePause) => "Mantiene la pausa de hasta diez años hasta que la reviertas",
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
            (Language::Es, TweakId::DisableFastStartup) => "Apaga el PC por completo. Evita fallos de controladores y de arranque dual.",
            (Language::Es, TweakId::DisableBackgroundApps) => "Las apps de Microsoft Store dejan de ejecutarse en segundo plano. Las notificaciones pueden retrasarse.",
            (Language::Es, TweakId::DisableSysMain) => "Apaga el servicio SysMain. Ayuda en PC con disco duro y poca RAM.",
            (Language::Es, TweakId::DisableDeliveryOptP2p) => "Desactiva la Optimización de distribución y ahorra datos",
            (Language::Es, TweakId::RemoveDefenderFull) => "Elimina Windows Defender del PC: archivos, servicios, controladores y tareas",

            (Language::De, TweakId::RemoveCopilot) => "Deinstalliert Copilot und verhindert eine Neuinstallation",
            (Language::De, TweakId::DisableRecall) => "Windows speichert keine Aufnahmen Ihres Bildschirms mehr",
            (Language::De, TweakId::DisableClickToDo) => "Schaltet KI-Aktionen für Bildschirminhalte aus",
            (Language::De, TweakId::DisableEdgeCopilot) => "Blendet Copilot-Schaltfläche und Seitenleiste in Edge aus",
            (Language::De, TweakId::UpdatesSafePause) => "Die Pause bleibt bis zu zehn Jahre aktiv, bis Sie sie rückgängig machen",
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
            (Language::De, TweakId::RemoveDefenderFull) => "Löscht Windows Defender vom PC: Dateien, Dienste, Treiber und Aufgaben",

            (Language::Ru, TweakId::RemoveCopilot) => "Удаляет Copilot и не даёт ему вернуться",
            (Language::Ru, TweakId::DisableRecall) => "Windows перестаёт сохранять снимки вашего экрана",
            (Language::Ru, TweakId::DisableClickToDo) => "Отключает ИИ-действия для содержимого экрана",
            (Language::Ru, TweakId::DisableEdgeCopilot) => "Скрывает кнопку и панель Copilot в Edge",
            (Language::Ru, TweakId::UpdatesSafePause) => "Пауза сохраняется до десяти лет, пока вы её не отмените",
            (Language::Ru, TweakId::UpdatesFullBlock) => "Отключает Центр обновления Windows и блокирует даже исправления безопасности",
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
            (Language::Ru, TweakId::RemoveDefenderFull) => "Удаляет Windows Defender с ПК: файлы, службы, драйверы и задачи",

            (Language::Zh, TweakId::RemoveCopilot) => "卸载 Copilot 并防止它再次出现",
            (Language::Zh, TweakId::DisableRecall) => "Windows 不再保存屏幕快照",
            (Language::Zh, TweakId::DisableClickToDo) => "关闭针对屏幕内容的 AI 操作",
            (Language::Zh, TweakId::DisableEdgeCopilot) => "隐藏 Edge 里的 Copilot 按钮和侧边栏",
            (Language::Zh, TweakId::UpdatesSafePause) => "保留最长十年的暂停设置，直到你撤销",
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
            (Language::Zh, TweakId::RemoveDefenderFull) => "从电脑上清除 Windows Defender：文件、服务、驱动和计划任务",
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
            (Language::Es, ActionId::RestartExplorer) => "Reiniciar el Explorador",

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
            (Language::Ru, ActionId::EmptyRecycleBin) => "Очистить Корзину",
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
            (Language::PtBr, ActionId::ResetNetworkStack) => "Redefine Winsock e TCP/IP. Exige reiniciar e apaga IP fixo.",

            (Language::En, ActionId::CleanTempFiles) => "Deletes temporary files that aren't in use",
            (Language::En, ActionId::CleanUpdateCache) => "Deletes update files that were already downloaded",
            (Language::En, ActionId::EmptyRecycleBin) => "Empties the Recycle Bin on every drive",
            (Language::En, ActionId::CleanupWinSxs) => "WinSxS cleanup with DISM. It can take a few minutes.",
            (Language::En, ActionId::CreateRestorePoint) => "Saves the current state of Windows so you can go back",
            (Language::En, ActionId::RemoveBloatwareAppx) => "Removes preinstalled apps. Microsoft Store and system apps stay.",
            (Language::En, ActionId::FlushDns) => "Helps when a website won't load",
            (Language::En, ActionId::ResetNetworkStack) => "Resets Winsock and TCP/IP. Needs a restart and clears a fixed IP.",

            (Language::Es, ActionId::CleanTempFiles) => "Borra archivos temporales que no están en uso",
            (Language::Es, ActionId::CleanUpdateCache) => "Borra archivos de actualización ya descargados",
            (Language::Es, ActionId::EmptyRecycleBin) => "Vacía la Papelera de reciclaje de todas las unidades",
            (Language::Es, ActionId::CleanupWinSxs) => "Limpieza de WinSxS con DISM. Puede tardar unos minutos.",
            (Language::Es, ActionId::CreateRestorePoint) => "Guarda el estado actual de Windows para volver si hace falta",
            (Language::Es, ActionId::RemoveBloatwareAppx) => "Quita apps preinstaladas. Microsoft Store y las apps del sistema se quedan.",
            (Language::Es, ActionId::FlushDns) => "Ayuda cuando una web no carga",
            (Language::Es, ActionId::ResetNetworkStack) => "Restablece Winsock y TCP/IP. Hay que reiniciar y se borra la IP fija.",

            (Language::De, ActionId::CleanTempFiles) => "Löscht temporäre Dateien, die nicht verwendet werden",
            (Language::De, ActionId::CleanUpdateCache) => "Löscht bereits heruntergeladene Updatedateien",
            (Language::De, ActionId::EmptyRecycleBin) => "Leert den Papierkorb auf allen Laufwerken",
            (Language::De, ActionId::CleanupWinSxs) => "WinSxS-Bereinigung mit DISM. Kann einige Minuten dauern.",
            (Language::De, ActionId::CreateRestorePoint) => "Speichert den aktuellen Zustand von Windows für den Notfall",
            (Language::De, ActionId::RemoveBloatwareAppx) => "Entfernt vorinstallierte Apps. Microsoft Store und System-Apps bleiben.",
            (Language::De, ActionId::FlushDns) => "Hilft, wenn eine Website nicht lädt",
            (Language::De, ActionId::ResetNetworkStack) => "Setzt Winsock und TCP/IP zurück. Erfordert einen Neustart und löscht eine feste IP.",

            (Language::Ru, ActionId::CleanTempFiles) => "Удаляет неиспользуемые временные файлы",
            (Language::Ru, ActionId::CleanUpdateCache) => "Удаляет уже скачанные файлы обновлений",
            (Language::Ru, ActionId::EmptyRecycleBin) => "Очищает Корзину на всех дисках",
            (Language::Ru, ActionId::CleanupWinSxs) => "Очистка WinSxS через DISM. Может занять несколько минут.",
            (Language::Ru, ActionId::CreateRestorePoint) => "Сохраняет текущее состояние Windows, чтобы можно было вернуться",
            (Language::Ru, ActionId::RemoveBloatwareAppx) => "Удаляет предустановленные приложения. Microsoft Store и системные остаются.",
            (Language::Ru, ActionId::FlushDns) => "Помогает, если сайт не открывается",
            (Language::Ru, ActionId::ResetNetworkStack) => "Сбрасывает Winsock и TCP/IP. Нужна перезагрузка, статический IP сбросится.",

            (Language::Zh, ActionId::CleanTempFiles) => "删除未在使用的临时文件",
            (Language::Zh, ActionId::CleanUpdateCache) => "删除已下载的更新文件",
            (Language::Zh, ActionId::EmptyRecycleBin) => "清空所有磁盘的回收站",
            (Language::Zh, ActionId::CleanupWinSxs) => "用 DISM 清理 WinSxS，可能需要几分钟",
            (Language::Zh, ActionId::CreateRestorePoint) => "保存 Windows 当前状态，需要时可以恢复",
            (Language::Zh, ActionId::RemoveBloatwareAppx) => "移除预装应用，保留 Microsoft Store 和系统应用",
            (Language::Zh, ActionId::FlushDns) => "网页打不开时可以试试",
            (Language::Zh, ActionId::ResetNetworkStack) => "重置 Winsock 和 TCP/IP，需要重启，固定 IP 会被清除",
            (_, ActionId::SetDnsCloudflare | ActionId::SetDnsGoogle | ActionId::SetDnsQuad9 |
                ActionId::SetDnsDhcp | ActionId::RestoreDnsOriginal | ActionId::RestartExplorer) => self.action_info(action)[1].1,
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
            Language::PtBr => "Executando",
            Language::En => "Working",
            Language::Es => "Ejecutando",
            Language::De => "Wird ausgeführt",
            Language::Ru => "Выполняется",
            Language::Zh => "正在执行",
        }
    }


    pub fn bloat_found_label(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr if count == 1 => "1 app encontrado".to_string(),
            Language::PtBr => format!("{} apps encontrados", count),
            Language::En if count == 1 => "1 app found".to_string(),
            Language::En => format!("{} apps found", count),
            Language::Es if count == 1 => "1 app encontrada".to_string(),
            Language::Es => format!("{} apps encontradas", count),
            Language::De if count == 1 => "1 App gefunden".to_string(),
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
            Language::PtBr => "O cliente do OneDrive será desinstalado e a sincronização ficará bloqueada. Arquivos locais serão preservados.",
            Language::En => "The OneDrive client will be uninstalled and syncing will be blocked. Local files will be kept.",
            Language::Es => "Se desinstalará el cliente de OneDrive y se bloqueará la sincronización. Se conservarán los archivos locales.",
            Language::De => "Der OneDrive-Client wird deinstalliert und die Synchronisierung gesperrt. Lokale Dateien bleiben erhalten.",
            Language::Ru => "Клиент OneDrive будет удалён, а синхронизация заблокирована. Локальные файлы сохранятся.",
            Language::Zh => "将卸载 OneDrive 客户端并阻止同步。本地文件会保留。",
        }
    }

    pub fn full_block_warning_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Bloquear o Windows Update?",
            Language::En => "Block Windows Update?",
            Language::Es => "¿Bloquear Windows Update?",
            Language::De => "Windows Update sperren?",
            Language::Ru => "Заблокировать Центр обновления Windows?",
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
        if id == TweakId::RemoveDefenderFull {
            return match (self.lang, enabled) {
                (Language::PtBr, true) => "Windows Defender removido. Reinicie o PC para concluir",
                (Language::PtBr, false) => "Windows Defender restaurado. Reinicie o PC para concluir",
                (Language::En, true) => "Windows Defender removed. Restart the PC to finish",
                (Language::En, false) => "Windows Defender restored. Restart the PC to finish",
                (Language::Es, true) => "Windows Defender quitado. Reinicia el PC para terminar",
                (Language::Es, false) => "Windows Defender restaurado. Reinicia el PC para terminar",
                (Language::De, true) => "Windows Defender entfernt. Starten Sie den PC neu, um abzuschließen",
                (Language::De, false) => "Windows Defender wiederhergestellt. Starten Sie den PC neu, um abzuschließen",
                (Language::Ru, true) => "Windows Defender удалён. Перезагрузите ПК для завершения",
                (Language::Ru, false) => "Windows Defender восстановлен. Перезагрузите ПК для завершения",
                (Language::Zh, true) => "Windows Defender 已移除，重启电脑即可完成",
                (Language::Zh, false) => "Windows Defender 已恢复，重启电脑即可完成",
            }
            .to_string();
        }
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
            match self.lang {
                Language::Zh => format!("{}：{}", name, detail),
                _ => format!("{}: {}", name, detail),
            }
        }
    }

    pub fn toast_preset_done(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr if count == 1 => "1 otimização aplicada".to_string(),
            Language::PtBr => format!("{} otimizações aplicadas", count),
            Language::En if count == 1 => "1 optimization applied".to_string(),
            Language::En => format!("{} optimizations applied", count),
            Language::Es if count == 1 => "1 ajuste aplicado".to_string(),
            Language::Es => format!("{} ajustes aplicados", count),
            Language::De if count == 1 => "1 Optimierung angewendet".to_string(),
            Language::De => format!("{} Optimierungen angewendet", count),
            Language::Ru => format!("Применено опций: {}", count),
            Language::Zh => format!("已应用 {} 项优化", count),
        }
    }

    pub fn toast_restored_all(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr if count == 1 => "1 item restaurado".to_string(),
            Language::PtBr => format!("{} itens restaurados", count),
            Language::En if count == 1 => "1 item restored".to_string(),
            Language::En => format!("{} items restored", count),
            Language::Es if count == 1 => "1 elemento restaurado".to_string(),
            Language::Es => format!("{} elementos restaurados", count),
            Language::De if count == 1 => "1 Eintrag wiederhergestellt".to_string(),
            Language::De => format!("{} Einträge wiederhergestellt", count),
            Language::Ru => format!("Восстановлено пунктов: {}", count),
            Language::Zh => format!("已还原 {} 项", count),
        }
    }

    pub fn toast_imported(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr if count == 1 => "Perfil importado com 1 ajuste".to_string(),
            Language::PtBr => format!("Perfil importado com {} ajustes", count),
            Language::En if count == 1 => "Profile imported with 1 option".to_string(),
            Language::En => format!("Profile imported with {} options", count),
            Language::Es if count == 1 => "Perfil importado con 1 ajuste".to_string(),
            Language::Es => format!("Perfil importado con {} ajustes", count),
            Language::De if count == 1 => "Profil mit 1 Option importiert".to_string(),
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

    pub fn protection_enabled(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Ativada",
            Language::En => "On",
            Language::Es => "Activada",
            Language::De => "Ein",
            Language::Ru => "Включена",
            Language::Zh => "已开启",
        }
    }

    pub fn protection_disabled(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Desativada",
            Language::En => "Off",
            Language::Es => "Desactivada",
            Language::De => "Aus",
            Language::Ru => "Выключена",
            Language::Zh => "已关闭",
        }
    }

    pub fn scan_loading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Verificando…",
            Language::En => "Checking…",
            Language::Es => "Comprobando…",
            Language::De => "Wird geprüft…",
            Language::Ru => "Проверка…",
            Language::Zh => "正在检查…",
        }
    }

    pub fn scan_partial(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Alguns itens não puderam ser verificados",
            Language::En => "Some items could not be checked",
            Language::Es => "No se pudieron comprobar algunos elementos",
            Language::De => "Einige Einträge konnten nicht geprüft werden",
            Language::Ru => "Некоторые элементы не удалось проверить",
            Language::Zh => "部分项目无法检查",
        }
    }

    pub fn btn_close(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Fechar",
            Language::En => "Close",
            Language::Es => "Cerrar",
            Language::De => "Schließen",
            Language::Ru => "Закрыть",
            Language::Zh => "关闭",
        }
    }

    pub fn apps_empty(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Nenhum aplicativo encontrado",
            Language::En => "No apps found",
            Language::Es => "No se encontraron aplicaciones",
            Language::De => "Keine Apps gefunden",
            Language::Ru => "Приложения не найдены",
            Language::Zh => "未找到应用",
        }
    }

    pub fn apps_partial(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Lista incompleta. Atualize para tentar de novo.",
            Language::En => "Incomplete list. Refresh to try again.",
            Language::Es => "Lista incompleta. Actualiza para volver a intentar.",
            Language::De => "Liste unvollständig. Zum Wiederholen aktualisieren.",
            Language::Ru => "Список неполный. Обновите его, чтобы повторить попытку.",
            Language::Zh => "列表不完整。请刷新后重试。",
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
            Language::PtBr if count == 1 => "1 app instalado".to_string(),
            Language::PtBr => format!("{} apps instalados", count),
            Language::En if count == 1 => "1 installed app".to_string(),
            Language::En => format!("{} installed apps", count),
            Language::Es if count == 1 => "1 aplicación instalada".to_string(),
            Language::Es => format!("{} aplicaciones instaladas", count),
            Language::De if count == 1 => "1 installierte App".to_string(),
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

    pub fn tag_hibernation_off(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Hibernação desativada",
            Language::En => "Hibernation is off",
            Language::Es => "Hibernación desactivada",
            Language::De => "Ruhezustand ist ausgeschaltet",
            Language::Ru => "Гибернация отключена",
            Language::Zh => "休眠已关闭",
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

    pub fn catalog_checked(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr if count == 1 => "1 item do catálogo analisado".into(),
            Language::PtBr => format!("{count} itens do catálogo analisados"),
            Language::En if count == 1 => "1 catalog entry checked".into(),
            Language::En => format!("{count} catalog entries checked"),
            Language::Es if count == 1 => "1 entrada del catálogo revisada".into(),
            Language::Es => format!("{count} entradas del catálogo revisadas"),
            Language::De if count == 1 => "1 Katalogeintrag geprüft".into(),
            Language::De => format!("{count} Katalogeinträge geprüft"),
            Language::Ru => format!("Проверено в каталоге: {count}"),
            Language::Zh => format!("已检查 {count} 个目录条目"),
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

    pub fn drivers_devices_detected(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr if count == 1 => "1 dispositivo detectado".to_string(),
            Language::PtBr => format!("{count} dispositivos detectados"),
            Language::En if count == 1 => "1 device detected".to_string(),
            Language::En => format!("{count} devices detected"),
            Language::Es if count == 1 => "1 dispositivo detectado".to_string(),
            Language::Es => format!("{count} dispositivos detectados"),
            Language::De if count == 1 => "1 Gerät erkannt".to_string(),
            Language::De => format!("{count} Geräte erkannt"),
            Language::Ru => format!("Обнаружено устройств: {count}"),
            Language::Zh => format!("检测到 {count} 个设备"),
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
            Language::De => "Aktualisieren Sie Treiber mit Warnhinweis einzeln",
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
                "Falha na conexão segura. Confira a data e a hora do PC.",
                "Secure connection failed. Check the PC date and time.",
                "Falló la conexión segura. Revisa la fecha y la hora del PC.",
                "Sichere Verbindung fehlgeschlagen. Prüfen Sie Datum und Uhrzeit des PCs.",
                "Ошибка защищённого соединения. Проверьте дату и время на ПК.",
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
                (Language::PtBr, true) => "Verificação incompleta em 1 dispositivo".to_string(),
                (Language::PtBr, false) => format!("Verificação incompleta em {count} dispositivos"),
                (Language::En, true) => "Incomplete check for 1 device".to_string(),
                (Language::En, false) => format!("Incomplete checks for {count} devices"),
                (Language::Es, true) => "Revisión incompleta de 1 dispositivo".to_string(),
                (Language::Es, false) => format!("Revisión incompleta de {count} dispositivos"),
                (Language::De, true) => "1 Gerät nur teilweise geprüft".to_string(),
                (Language::De, false) => format!("{count} Geräte nur teilweise geprüft"),
                (Language::Ru, _) => format!("Проверено не полностью: {count}"),
                (Language::Zh, _) => format!("{count} 个设备未完成检查"),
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
                "O Windows Update não oferece mais essa atualização. Busque de novo.",
                "Windows Update no longer offers this update. Search again.",
                "Windows Update ya no ofrece esta actualización. Busca de nuevo.",
                "Windows Update bietet dieses Update nicht mehr an. Suchen Sie erneut.",
                "Центр обновления Windows больше не предлагает это обновление. Повторите поиск.",
                "Windows 更新不再提供此更新，请重新搜索",
            ),
            Failure::DeviceChanged => pick(
                "O driver do dispositivo mudou desde a busca. Busque de novo.",
                "The device driver changed since the search. Search again.",
                "El controlador del dispositivo cambió desde la búsqueda. Busca de nuevo.",
                "Der Gerätetreiber hat sich seit der Suche geändert. Suchen Sie erneut.",
                "Драйвер устройства изменился после поиска. Повторите поиск.",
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
                "Outra instalação está em andamento. Tente de novo depois.",
                "Another installation is in progress. Try again later.",
                "Hay otra instalación en curso. Inténtalo más tarde.",
                "Eine andere Installation läuft bereits. Versuchen Sie es später erneut.",
                "Уже выполняется другая установка. Повторите попытку позже.",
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
                Language::PtBr => format!("A instalação terminou, mas a versão ainda é {installed}. A mais recente é {latest}."),
                Language::En => format!("Setup finished, but the version is still {installed}. The latest is {latest}."),
                Language::Es => format!("La instalación terminó, pero la versión sigue siendo {installed}. La más reciente es {latest}."),
                Language::De => format!("Die Installation ist fertig, aber die Version ist noch {installed}. Die neueste ist {latest}."),
                Language::Ru => format!("Установка завершена, но версия всё ещё {installed}. Последняя версия: {latest}."),
                Language::Zh => format!("安装已完成，但版本仍为 {installed}，最新版本为 {latest}"),
            },
            Failure::StillMissing => pick(
                "A instalação terminou, mas o componente continua incompleto",
                "Setup finished, but the component is still incomplete",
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
            Failure::ExtensionPackage => pick(
                "O pacote é só uma extensão do driver e não substitui o driver atual",
                "The package is only a driver extension and does not replace the current driver",
                "El paquete es solo una extensión del controlador y no reemplaza el controlador actual",
                "Das Paket ist nur eine Treibererweiterung und ersetzt den aktuellen Treiber nicht",
                "Пакет является только расширением драйвера и не заменяет текущий драйвер",
                "该软件包只是驱动程序扩展，不能替换当前驱动程序",
            ),
            Failure::DriverBlocked => pick(
                "Uma política do sistema bloqueia a instalação deste driver",
                "A system policy blocks installing this driver",
                "Una directiva del sistema bloquea la instalación de este controlador",
                "Eine Systemrichtlinie blockiert die Installation dieses Treibers",
                "Системная политика запрещает установку этого драйвера",
                "系统策略阻止安装此驱动程序",
            ),
            Failure::DriverStoreFailed => pick(
                "O Windows não conseguiu adicionar o pacote ao repositório de drivers",
                "Windows could not add the package to the driver store",
                "Windows no pudo agregar el paquete al almacén de controladores",
                "Windows konnte das Paket nicht zum Treiberspeicher hinzufügen",
                "Windows не удалось добавить пакет в хранилище драйверов",
                "Windows 无法将软件包添加到驱动程序存储",
            ),
            Failure::Wow64 => pick(
                "Drivers só podem ser instalados pela versão de 64 bits do app",
                "Drivers can only be installed by the 64-bit version of the app",
                "Los controladores solo se pueden instalar con la versión de 64 bits de la app",
                "Treiber können nur mit der 64-Bit-Version der App installiert werden",
                "Драйверы можно установить только 64-разрядной версией приложения",
                "只能使用 64 位版本的应用安装驱动程序",
            ),
            Failure::Setup(code) => match l {
                Language::PtBr => format!("A instalação do dispositivo falhou com o código {code:#010X}"),
                Language::En => format!("Device setup failed with code {code:#010X}"),
                Language::Es => format!("La instalación del dispositivo falló con el código {code:#010X}"),
                Language::De => format!("Die Geräteinstallation ist mit Code {code:#010X} fehlgeschlagen"),
                Language::Ru => format!("Установка устройства завершилась ошибкой {code:#010X}"),
                Language::Zh => format!("设备安装失败，代码 {code:#010X}"),
            },
            Failure::DiskFull => pick(
                "Não há espaço suficiente no disco",
                "There is not enough space on the disk",
                "No hay suficiente espacio en el disco",
                "Auf dem Datenträger ist nicht genügend Speicherplatz frei",
                "Недостаточно места на диске",
                "磁盘空间不足",
            ),
            Failure::Corrupted => pick(
                "O arquivo baixado não confere com o original. Tente de novo.",
                "The downloaded file does not match the original. Try again.",
                "El archivo descargado no coincide con el original. Inténtalo de nuevo.",
                "Die heruntergeladene Datei stimmt nicht mit dem Original überein. Versuchen Sie es erneut.",
                "Загруженный файл не совпадает с оригиналом. Повторите попытку.",
                "下载的文件与原始文件不一致，请重试",
            ),
            Failure::RateLimited => pick(
                "O GitHub limitou as consultas por enquanto. Tente de novo mais tarde.",
                "GitHub is limiting requests for now. Try again later.",
                "GitHub está limitando las consultas por ahora. Inténtalo más tarde.",
                "GitHub begrenzt Anfragen gerade. Versuchen Sie es später erneut.",
                "GitHub временно ограничил запросы. Повторите попытку позже.",
                "GitHub 暂时限制了请求，请稍后重试",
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

    pub fn startup_error(&self, error: &StartupError) -> String {
        let l = self.lang;
        let text = |pt: &str, en: &str, es: &str, de: &str, ru: &str, zh: &str| {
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
        match error {
            StartupError::DisabledByWindows => text(
                "Desativado no Windows. Altere pelo Gerenciador de Tarefas.",
                "Disabled in Windows. Change it in Task Manager.",
                "Desactivado en Windows. Cámbialo desde el Administrador de tareas.",
                "In Windows deaktiviert. Ändern Sie es im Task-Manager.",
                "Отключено в Windows. Измените это в диспетчере задач.",
                "已在 Windows 中禁用，请在任务管理器中更改",
            ),
            StartupError::Missing => text(
                "Este item de inicialização não existe mais",
                "This startup item no longer exists",
                "Este elemento de inicio ya no existe",
                "Dieser Autostarteintrag existiert nicht mehr",
                "Этот элемент автозагрузки больше не существует",
                "此启动项已不存在",
            ),
            StartupError::BackupMissing => text(
                "A cópia salva deste item não foi encontrada",
                "The saved copy of this item was not found",
                "No se encontró la copia guardada de este elemento",
                "Die gespeicherte Kopie dieses Eintrags wurde nicht gefunden",
                "Сохранённая копия этого элемента не найдена",
                "未找到此项目的已保存副本",
            ),
            StartupError::BackupInvalid => text(
                "A cópia salva deste item está danificada",
                "The saved copy of this item is damaged",
                "La copia guardada de este elemento está dañada",
                "Die gespeicherte Kopie dieses Eintrags ist beschädigt",
                "Сохранённая копия этого элемента повреждена",
                "此项目的已保存副本已损坏",
            ),
            StartupError::EntryExists => text(
                "O programa já criou outra versão deste item",
                "The program already created another version of this item",
                "El programa ya creó otra versión de este elemento",
                "Das Programm hat bereits eine andere Version dieses Eintrags erstellt",
                "Программа уже создала другую версию этого элемента",
                "该程序已创建此项目的另一个版本",
            ),
            StartupError::Unsupported => text(
                "Este item de inicialização não pode ser alterado por aqui",
                "This startup item cannot be changed here",
                "Este elemento de inicio no se puede cambiar aquí",
                "Dieser Autostarteintrag kann hier nicht geändert werden",
                "Этот элемент автозагрузки нельзя изменить здесь",
                "无法在此更改此启动项",
            ),
            StartupError::AccessDenied => text(
                "O Windows negou o acesso a este item",
                "Windows denied access to this item",
                "Windows denegó el acceso a este elemento",
                "Windows hat den Zugriff auf diesen Eintrag verweigert",
                "Windows запретила доступ к этому элементу",
                "Windows 拒绝访问此项目",
            ),
            StartupError::Windows(detail) => {
                let detail = clean_detail(detail);
                if detail.is_empty() {
                    text(
                        "O Windows não conseguiu alterar este item",
                        "Windows could not change this item",
                        "Windows no pudo cambiar este elemento",
                        "Windows konnte diesen Eintrag nicht ändern",
                        "Windows не удалось изменить этот элемент",
                        "Windows 无法更改此项目",
                    )
                } else {
                    match l {
                        Language::PtBr => format!("O Windows informou um erro: {detail}"),
                        Language::En => format!("Windows reported an error: {detail}"),
                        Language::Es => format!("Windows informó un error: {detail}"),
                        Language::De => format!("Windows meldete einen Fehler: {detail}"),
                        Language::Ru => format!("Windows сообщила об ошибке: {detail}"),
                        Language::Zh => format!("Windows 报告错误：{detail}"),
                    }
                }
            }
        }
    }

    pub fn uninstall_error(&self, name: &str, error: &UninstallError) -> String {
        let l = self.lang;
        match error {
            UninstallError::Locked => match l {
                Language::PtBr => format!("{name} não pode ser desinstalado por aqui"),
                Language::En => format!("{name} cannot be uninstalled here"),
                Language::Es => format!("{name} no se puede desinstalar aquí"),
                Language::De => format!("{name} kann hier nicht deinstalliert werden"),
                Language::Ru => format!("{name} нельзя удалить здесь"),
                Language::Zh => format!("无法在此卸载 {name}"),
            },
            UninstallError::UninstallerMissing => match l {
                Language::PtBr => format!("O desinstalador de {name} não foi encontrado"),
                Language::En => format!("The uninstaller for {name} was not found"),
                Language::Es => format!("No se encontró el desinstalador de {name}"),
                Language::De => format!("Das Deinstallationsprogramm für {name} wurde nicht gefunden"),
                Language::Ru => format!("Программа удаления {name} не найдена"),
                Language::Zh => format!("未找到 {name} 的卸载程序"),
            },
            UninstallError::StartFailed(detail) => {
                let detail = clean_detail(detail);
                let base = match l {
                    Language::PtBr => format!("Não foi possível abrir o desinstalador de {name}"),
                    Language::En => format!("Could not start the uninstaller for {name}"),
                    Language::Es => format!("No se pudo abrir el desinstalador de {name}"),
                    Language::De => format!("Das Deinstallationsprogramm für {name} konnte nicht gestartet werden"),
                    Language::Ru => format!("Не удалось запустить программу удаления {name}"),
                    Language::Zh => format!("无法启动 {name} 的卸载程序"),
                };
                match (l, detail.is_empty()) {
                    (_, true) => base,
                    (Language::Zh, false) => format!("{base}：{detail}"),
                    (_, false) => format!("{base}: {detail}"),
                }
            }
            UninstallError::StoreRefused(Some(code)) => match l {
                Language::PtBr => format!("O Windows não conseguiu remover {name}. Código {code}."),
                Language::En => format!("Windows could not remove {name}. Code {code}."),
                Language::Es => format!("Windows no pudo quitar {name}. Código {code}."),
                Language::De => format!("Windows konnte {name} nicht entfernen. Code {code}."),
                Language::Ru => format!("Windows не удалось удалить {name}. Код {code}."),
                Language::Zh => format!("Windows 无法移除 {name}，代码 {code}"),
            },
            UninstallError::StoreRefused(None) => match l {
                Language::PtBr => format!("O Windows não conseguiu remover {name}"),
                Language::En => format!("Windows could not remove {name}"),
                Language::Es => format!("Windows no pudo quitar {name}"),
                Language::De => format!("Windows konnte {name} nicht entfernen"),
                Language::Ru => format!("Windows не удалось удалить {name}"),
                Language::Zh => format!("Windows 无法移除 {name}"),
            },
            UninstallError::TimedOut => match l {
                Language::PtBr => format!("Tempo esgotado ao remover {name}. Confira a lista novamente."),
                Language::En => format!("Timed out while removing {name}. Check the list again."),
                Language::Es => format!("Tiempo agotado al eliminar {name}. Revisa la lista."),
                Language::De => format!("Zeitüberschreitung beim Entfernen von {name}. Prüfen Sie die Liste."),
                Language::Ru => format!("Истекло время удаления {name}. Проверьте список."),
                Language::Zh => format!("删除 {name} 超时。请重新查看列表。"),
            },
            UninstallError::Unconfirmed => match l {
                Language::PtBr => format!("Não foi possível confirmar a remoção de {name}."),
                Language::En => format!("Could not confirm removal of {name}."),
                Language::Es => format!("No se pudo confirmar la eliminación de {name}."),
                Language::De => format!("Entfernung von {name} konnte nicht bestätigt werden."),
                Language::Ru => format!("Не удалось подтвердить удаление {name}."),
                Language::Zh => format!("无法确认是否已删除 {name}。"),
            },
            UninstallError::StillInstalled => self.toast_app_kept(name),
        }
    }

    pub fn appx_error(&self, error: &AppxError) -> String {
        match (self.lang, error) {
            (Language::PtBr, AppxError::InventoryFailed) => "Não foi possível verificar os apps instalados",
            (Language::En, AppxError::InventoryFailed) => "Could not check the installed apps",
            (Language::Es, AppxError::InventoryFailed) => "No se pudieron revisar las aplicaciones instaladas",
            (Language::De, AppxError::InventoryFailed) => "Die installierten Apps konnten nicht geprüft werden",
            (Language::Ru, AppxError::InventoryFailed) => "Не удалось проверить установленные приложения",
            (Language::Zh, AppxError::InventoryFailed) => "无法检查已安装的应用",
            (Language::PtBr, AppxError::ProvisionedCheckFailed) => "Não foi possível verificar os apps para novos perfis",
            (Language::En, AppxError::ProvisionedCheckFailed) => "Could not check the apps for new profiles",
            (Language::Es, AppxError::ProvisionedCheckFailed) => "No se pudieron revisar las aplicaciones para perfiles nuevos",
            (Language::De, AppxError::ProvisionedCheckFailed) => "Die Apps für neue Profile konnten nicht geprüft werden",
            (Language::Ru, AppxError::ProvisionedCheckFailed) => "Не удалось проверить приложения для новых профилей",
            (Language::Zh, AppxError::ProvisionedCheckFailed) => "无法检查适用于新用户的应用",
            (Language::PtBr, AppxError::RemovalFailed) => "O Windows não concluiu a remoção dos apps",
            (Language::En, AppxError::RemovalFailed) => "Windows did not finish removing the apps",
            (Language::Es, AppxError::RemovalFailed) => "Windows no terminó de quitar las aplicaciones",
            (Language::De, AppxError::RemovalFailed) => "Windows hat das Entfernen der Apps nicht abgeschlossen",
            (Language::Ru, AppxError::RemovalFailed) => "Windows не завершила удаление приложений",
            (Language::Zh, AppxError::RemovalFailed) => "Windows 未完成应用移除",
        }
        .to_string()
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
                "Nicht genug freier Speicherplatz für den Wiederherstellungspunkt",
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

    pub fn action_issue(&self, issue: &ActionIssue) -> String {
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
            ActionIssue::UpdateCacheFailed => text(
                "Não foi possível confirmar a limpeza do cache ou a restauração dos serviços.",
                "Could not confirm cache cleanup or service restoration.",
                "No se pudo confirmar la limpieza de la caché o la restauración de los servicios.",
                "Cache-Bereinigung oder Wiederherstellung der Dienste konnte nicht bestätigt werden.",
                "Не удалось подтвердить очистку кэша или восстановление служб.",
                "无法确认缓存清理或服务恢复。",
            ),
            ActionIssue::ExplorerRestartFailed => text(
                "Não foi possível confirmar o reinício do Explorador.",
                "File Explorer restart could not be confirmed.",
                "No se pudo confirmar el reinicio del Explorador.",
                "Neustart des Explorers konnte nicht bestätigt werden.",
                "Не удалось подтвердить перезапуск Проводника.",
                "无法确认文件资源管理器是否重启。",
            ),
            ActionIssue::Timeout => text(
                "O Windows demorou demais para concluir esta tarefa",
                "Windows took too long to finish this task",
                "Windows tardó demasiado en terminar esta tarea",
                "Windows hat zu lange für diese Aufgabe gebraucht",
                "Windows слишком долго выполняла эту задачу",
                "Windows 完成此任务耗时过长",
            ),
            ActionIssue::RestorePoint(issue) => self.restore_issue(issue),
            ActionIssue::ComponentCleanupFailed(code) => {
                let code = format!("0x{:08X}", *code as u32);
                match self.lang {
                    Language::PtBr => format!("O DISM não conseguiu limpar o WinSxS e retornou o erro {code}"),
                    Language::En => format!("DISM could not clean up WinSxS and returned error {code}"),
                    Language::Es => format!("DISM no pudo limpiar WinSxS y devolvió el error {code}"),
                    Language::De => format!("DISM konnte WinSxS nicht bereinigen und meldete Fehler {code}"),
                    Language::Ru => format!("DISM не удалось очистить WinSxS, код ошибки {code}"),
                    Language::Zh => format!("DISM 无法清理 WinSxS，返回错误 {code}"),
                }
            }
            ActionIssue::DnsFlushFailed => text(
                "O Windows não conseguiu limpar o cache de DNS",
                "Windows could not clear the DNS cache",
                "Windows no pudo vaciar la caché de DNS",
                "Windows konnte den DNS-Cache nicht leeren",
                "Windows не удалось очистить кеш DNS",
                "Windows 无法清除 DNS 缓存",
            ),
            ActionIssue::NetworkResetFailed => text(
                "O Windows não conseguiu redefinir a rede",
                "Windows could not reset the network",
                "Windows no pudo restablecer la red",
                "Windows konnte das Netzwerk nicht zurücksetzen",
                "Windows не удалось сбросить сеть",
                "Windows 无法重置网络",
            ),
            ActionIssue::DnsChangeFailed => text(
                "O Windows não conseguiu alterar o DNS",
                "Windows could not change the DNS",
                "Windows no pudo cambiar el DNS",
                "Windows konnte die DNS-Server nicht ändern",
                "Windows не удалось изменить DNS",
                "Windows 无法更改 DNS",
            ),
            ActionIssue::NoActiveAdapter => text(
                "Nenhum adaptador de rede conectado foi encontrado",
                "No connected network adapter was found",
                "No se encontró ningún adaptador de red conectado",
                "Es wurde kein verbundener Netzwerkadapter gefunden",
                "Не найден подключённый сетевой адаптер",
                "未找到已连接的网络适配器",
            ),
            ActionIssue::BackupFailed => text(
                "Não foi possível salvar o backup das configurações atuais",
                "Could not save a backup of the current settings",
                "No se pudo guardar una copia de seguridad de la configuración actual",
                "Die Sicherung der aktuellen Einstellungen konnte nicht gespeichert werden",
                "Не удалось сохранить резервную копию текущих настроек",
                "无法保存当前设置的备份",
            ),
            ActionIssue::ToolStartFailed(tool) => match self.lang {
                Language::PtBr => format!("Não foi possível executar o {tool}"),
                Language::En => format!("Could not run {tool}"),
                Language::Es => format!("No se pudo ejecutar {tool}"),
                Language::De => format!("{tool} konnte nicht ausgeführt werden"),
                Language::Ru => format!("Не удалось запустить {tool}"),
                Language::Zh => format!("无法运行 {tool}"),
            },
            ActionIssue::RecycleBinFailed(code) => {
                let code = format!("0x{:08X}", *code as u32);
                match self.lang {
                    Language::PtBr => format!("O Windows não conseguiu esvaziar a Lixeira e retornou o erro {code}"),
                    Language::En => format!("Windows could not empty the Recycle Bin and returned error {code}"),
                    Language::Es => format!("Windows no pudo vaciar la Papelera de reciclaje y devolvió el error {code}"),
                    Language::De => format!("Windows konnte den Papierkorb nicht leeren und meldete Fehler {code}"),
                    Language::Ru => format!("Windows не удалось очистить корзину, код ошибки {code}"),
                    Language::Zh => format!("Windows 无法清空回收站，返回错误 {code}"),
                }
            }
            ActionIssue::AppSelectionRequired => text(
                "Escolha os apps que deseja remover",
                "Choose the apps you want to remove",
                "Elige las aplicaciones que quieres quitar",
                "Wählen Sie die Apps aus, die Sie entfernen möchten",
                "Выберите приложения, которые хотите удалить",
                "请选择要移除的应用",
            ),
            ActionIssue::RestoreFrequencyKept(None) => text(
                "O ponto de restauração foi criado, mas o intervalo entre pontos não voltou ao valor anterior",
                "The restore point was created but the interval between restore points was not set back",
                "El punto de restauración se creó, pero el intervalo entre puntos no volvió a su valor anterior",
                "Der Wiederherstellungspunkt wurde erstellt, aber der Abstand zwischen Wiederherstellungspunkten wurde nicht zurückgesetzt",
                "Точка восстановления создана, но интервал между точками не вернулся к прежнему значению",
                "已创建还原点，但还原点之间的间隔未恢复为原值",
            ),
            ActionIssue::RestoreFrequencyKept(Some(issue)) => {
                let interval = text(
                    "O intervalo entre pontos de restauração não voltou ao valor anterior",
                    "The interval between restore points was not set back",
                    "El intervalo entre puntos de restauración no volvió a su valor anterior",
                    "Der Abstand zwischen Wiederherstellungspunkten wurde nicht zurückgesetzt",
                    "Интервал между точками восстановления не вернулся к прежнему значению",
                    "还原点之间的间隔未恢复为原值",
                );
                let reason = self.restore_issue(issue);
                match self.lang {
                    Language::Zh => format!("{reason}。{interval}。"),
                    _ => format!("{reason}. {interval}."),
                }
            }
        }
    }

    pub fn tweak_issue(&self, issue: &TweakIssue) -> String {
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
            TweakIssue::Raw(detail) => detail.clone(),
            TweakIssue::Appx(error) => self.appx_error(error),
            TweakIssue::CopilotRemains => text(
                "O Microsoft Copilot continua instalado neste PC",
                "Microsoft Copilot is still installed on this PC",
                "Microsoft Copilot sigue instalado en este PC",
                "Microsoft Copilot ist weiterhin auf diesem PC installiert",
                "Microsoft Copilot всё ещё установлен на этом ПК",
                "Microsoft Copilot 仍安装在此电脑上",
            ),
            TweakIssue::DefenderTamper => text(
                "A Proteção contra adulteração está ligada. Desligue-a na Segurança do Windows e tente de novo.",
                "Tamper protection is on. Turn it off in Windows Security and try again.",
                "La Protección contra alteraciones está activada. Desactívala en Seguridad de Windows e inténtalo de nuevo.",
                "Der Manipulationsschutz ist aktiv. Deaktivieren Sie ihn in der Windows-Sicherheit und versuchen Sie es erneut.",
                "Включена защита от подделки. Отключите её в Безопасности Windows и повторите попытку.",
                "篡改防护已开启。请在 Windows 安全中心关闭后重试。",
            ),
            TweakIssue::DefenderBackupMissing => text(
                "O backup da remoção do Defender não foi encontrado.",
                "The Defender removal backup was not found.",
                "No se encontró la copia de seguridad de la eliminación de Defender.",
                "Die Sicherung der Defender-Entfernung wurde nicht gefunden.",
                "Резервная копия удаления Defender не найдена.",
                "找不到移除 Defender 的备份。",
            ),
            TweakIssue::DefenderIncomplete => text(
                "A remoção do Windows Defender não foi concluída. Reinicie o PC para concluir ou use o backup para restaurar.",
                "Windows Defender removal did not finish. Restart the PC to complete it or use the backup to restore.",
                "La eliminación de Windows Defender no se completó. Reinicia el PC para terminar o usa la copia de seguridad para restaurar.",
                "Das Entfernen von Windows Defender wurde nicht abgeschlossen. Starten Sie den PC neu, um es abzuschließen, oder stellen Sie die Sicherung wieder her.",
                "Удаление Windows Defender не завершено. Перезагрузите ПК для завершения или восстановите резервную копию.",
                "Windows Defender 移除未完成。请重启电脑以完成移除，或使用备份恢复。",
            ),
            TweakIssue::DefenderBackupFailed => text(
                "Não foi possível ler nem criar o backup da remoção. Nada foi alterado.",
                "Could not read or create the removal backup. Nothing was changed.",
                "No se pudo leer ni crear la copia de seguridad de la eliminación. No se cambió nada.",
                "Die Sicherung der Entfernung konnte nicht gelesen oder erstellt werden. Es wurde nichts geändert.",
                "Не удалось прочитать или создать резервную копию удаления. Ничего не изменено.",
                "无法读取或创建移除操作的备份。未做任何更改。",
            ),
            TweakIssue::DefenderPartial => text(
                "Parte do Windows Defender não foi removida. Reinicie o PC e tente de novo ou use o backup para restaurar.",
                "Part of Windows Defender could not be removed. Restart the PC and try again or use the backup to restore.",
                "No se pudo quitar parte de Windows Defender. Reinicia el PC e inténtalo de nuevo o usa la copia de seguridad para restaurar.",
                "Ein Teil von Windows Defender konnte nicht entfernt werden. Starten Sie den PC neu und versuchen Sie es erneut, oder stellen Sie die Sicherung wieder her.",
                "Часть Windows Defender удалить не удалось. Перезагрузите ПК и повторите попытку или восстановите резервную копию.",
                "部分 Windows Defender 组件未能移除。请重启电脑后重试，或使用备份恢复。",
            ),
            TweakIssue::DefenderRestoreFailed => text(
                "Não foi possível restaurar tudo do backup. O backup foi mantido. Reinicie o PC e tente restaurar de novo.",
                "Could not restore everything from the backup. The backup was kept. Restart the PC, then restore again.",
                "No se pudo restaurar todo desde la copia de seguridad. La copia se conservó. Reinicia el PC e intenta restaurar de nuevo.",
                "Nicht alles konnte aus der Sicherung wiederhergestellt werden. Die Sicherung wurde aufbewahrt. Starten Sie den PC neu und versuchen Sie erneut, sie wiederherzustellen.",
                "Не удалось восстановить всё из резервной копии. Копия сохранена. Перезагрузите ПК и повторите восстановление.",
                "未能从备份恢复全部内容。备份已保留。请重启电脑后再次恢复。",
            ),
            TweakIssue::OneDrive(OneDriveIssue::SetupMissing) => text(
                "O instalador do OneDrive não está neste PC",
                "The OneDrive installer is not on this PC",
                "El instalador de OneDrive no está en este PC",
                "Das OneDrive-Installationsprogramm fehlt auf diesem PC",
                "Установщик OneDrive отсутствует на этом ПК",
                "此电脑上没有 OneDrive 安装程序",
            ),
            TweakIssue::OneDrive(OneDriveIssue::SetupUntrusted) => text(
                "O instalador do OneDrive não tem uma assinatura digital válida",
                "The OneDrive installer has no valid digital signature",
                "El instalador de OneDrive no tiene una firma digital válida",
                "Das OneDrive-Installationsprogramm hat keine gültige digitale Signatur",
                "У установщика OneDrive нет действительной цифровой подписи",
                "OneDrive 安装程序没有有效的数字签名",
            ),
            TweakIssue::OneDrive(OneDriveIssue::SetupNotStarted) => text(
                "Não foi possível abrir o instalador do OneDrive",
                "Could not start the OneDrive installer",
                "No se pudo iniciar el instalador de OneDrive",
                "Das OneDrive-Installationsprogramm konnte nicht gestartet werden",
                "Не удалось запустить установщик OneDrive",
                "无法启动 OneDrive 安装程序",
            ),
            TweakIssue::OneDrive(OneDriveIssue::SetupTimeout) => text(
                "O instalador do OneDrive demorou demais para terminar",
                "The OneDrive installer took too long to finish",
                "El instalador de OneDrive tardó demasiado en terminar",
                "Das OneDrive-Installationsprogramm hat zu lange gebraucht",
                "Установщик OneDrive работал слишком долго",
                "OneDrive 安装程序运行时间过长",
            ),
            TweakIssue::OneDrive(OneDriveIssue::SetupFailed(code)) => {
                let code = format!("0x{:08X}", *code as u32);
                match self.lang {
                    Language::PtBr => format!("O instalador do OneDrive falhou com o erro {code}"),
                    Language::En => format!("The OneDrive installer failed with error {code}"),
                    Language::Es => format!("El instalador de OneDrive falló con el error {code}"),
                    Language::De => format!("Das OneDrive-Installationsprogramm meldete Fehler {code}"),
                    Language::Ru => format!("Установщик OneDrive завершился с ошибкой {code}"),
                    Language::Zh => format!("OneDrive 安装程序失败，错误 {code}"),
                }
            }
            TweakIssue::OneDrive(OneDriveIssue::StillInstalled) => text(
                "O OneDrive continua instalado depois da remoção",
                "OneDrive is still installed after removal",
                "OneDrive sigue instalado después de quitarlo",
                "OneDrive ist nach dem Entfernen weiterhin installiert",
                "OneDrive всё ещё установлен после удаления",
                "移除后 OneDrive 仍处于安装状态",
            ),
            TweakIssue::OneDrive(OneDriveIssue::ReinstallUnverified) => text(
                "Não foi possível confirmar a reinstalação do OneDrive",
                "Could not confirm that OneDrive was reinstalled",
                "No se pudo confirmar que OneDrive se reinstaló",
                "Die Neuinstallation von OneDrive konnte nicht bestätigt werden",
                "Не удалось подтвердить переустановку OneDrive",
                "无法确认 OneDrive 已重新安装",
            ),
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
            (Language::De, DriverSource::Catalog) => "Microsoft Update-Katalog",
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
            Language::Ru => "Центр обновления Windows заблокирован",
            Language::Zh => "Windows 更新已禁用",
        }
    }

    pub fn drivers_wu_blocked_desc(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "O Catálogo do Microsoft Update continua sendo consultado",
            Language::En => "The Microsoft Update Catalog is still searched",
            Language::Es => "Se sigue consultando el Catálogo de Microsoft Update",
            Language::De => "Der Microsoft Update-Katalog wird weiterhin durchsucht",
            Language::Ru => "Каталог Центра обновления Майкрософт по-прежнему проверяется",
            Language::Zh => "仍会搜索 Microsoft 更新目录",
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
            (Language::PtBr, ComponentState::Unverified) => "Versão mais recente não verificada".to_string(),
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
            Language::De => "Treiber für Grafik, Chipsatz, Datenträger und Notebook-Audio betreffen wichtige Funktionen. Der Bildschirm kann flackern und Windows kann einen Neustart verlangen.",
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
            (Language::PtBr, true) => "Pronto. Reinicie o PC para concluir.",
            (Language::En, false) => "Done",
            (Language::En, true) => "Done. Restart the PC to finish.",
            (Language::Es, false) => "Listo",
            (Language::Es, true) => "Listo. Reinicia el PC para terminar.",
            (Language::De, false) => "Fertig",
            (Language::De, true) => "Fertig. Starten Sie den PC neu, um abzuschließen.",
            (Language::Ru, false) => "Готово",
            (Language::Ru, true) => "Готово. Перезагрузите ПК для завершения.",
            (Language::Zh, false) => "完成",
            (Language::Zh, true) => "完成。请重启电脑以完成。",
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

    pub fn toast_close_blocked(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Aguarde o fim da operação para fechar",
            Language::En => "Wait for the operation to finish before closing",
            Language::Es => "Espera a que termine la operación antes de cerrar",
            Language::De => "Warten Sie vor dem Schließen, bis der Vorgang abgeschlossen ist",
            Language::Ru => "Дождитесь завершения операции перед закрытием",
            Language::Zh => "请等待操作完成后再关闭",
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

    fn info_sections(&self, text: [&'static str; 3]) -> [(&'static str, &'static str); 3] {
        let labels = match self.lang {
            Language::PtBr => ["O que é", "O que faz", "Contras"],
            Language::En => ["What it is", "What it does", "Downsides"],
            Language::Es => ["Qué es", "Qué hace", "Contras"],
            Language::De => ["Was es ist", "Was es bewirkt", "Nachteile"],
            Language::Ru => ["Что это", "Что делает", "Минусы"],
            Language::Zh => ["是什么", "作用", "缺点"],
        };
        [(labels[0], text[0]), (labels[1], text[1]), (labels[2], text[2])]
    }

    pub fn tweak_info(&self, id: TweakId) -> [(&'static str, &'static str); 3] {
        self.info_sections(match (self.lang, id) {
            (Language::PtBr, TweakId::RemoveCopilot) => ["O assistente de IA da Microsoft que vem instalado no Windows", "Desinstala o app Copilot de todas as contas e ativa políticas que impedem que ele volte", "Desligar a opção remove as políticas, mas não reinstala o app. Para voltar a usar, instale o Copilot pela Microsoft Store."],
            (Language::En, TweakId::RemoveCopilot) => ["Microsoft's AI assistant that comes installed with Windows", "Uninstalls the Copilot app from every account and turns on policies that keep it from coming back", "Turning this off removes the policies but does not reinstall the app. To use it again, install Copilot from the Microsoft Store."],
            (Language::Es, TweakId::RemoveCopilot) => ["El asistente de IA de Microsoft que viene instalado en Windows", "Desinstala la app Copilot de todas las cuentas y activa directivas que impiden que vuelva", "Al desactivar la opción se quitan las directivas, pero la app no se reinstala. Para volver a usarla, instala Copilot desde Microsoft Store."],
            (Language::De, TweakId::RemoveCopilot) => ["Der KI-Assistent von Microsoft, der mit Windows vorinstalliert ist", "Deinstalliert die Copilot-App für alle Konten und aktiviert Richtlinien, die eine Rückkehr verhindern", "Beim Ausschalten werden die Richtlinien entfernt, die App wird aber nicht neu installiert. Um sie wieder zu nutzen, installieren Sie Copilot aus dem Microsoft Store."],
            (Language::Ru, TweakId::RemoveCopilot) => ["ИИ-помощник Microsoft, который предустановлен в Windows", "Удаляет приложение Copilot из всех учётных записей и включает политики, которые не дают ему вернуться", "При отключении политики снимаются, но приложение не переустанавливается. Чтобы снова пользоваться им, установите Copilot из Microsoft Store."],
            (Language::Zh, TweakId::RemoveCopilot) => ["Windows 预装的 Microsoft AI 助手", "为所有账户卸载 Copilot 应用，并启用阻止它重新出现的策略", "关闭此选项只会移除策略，不会重新安装应用。如需再次使用，请从 Microsoft Store 安装 Copilot。"],
            (Language::PtBr, TweakId::DisableRecall) => ["Recurso dos PCs Copilot+ que salva capturas da tela a cada poucos segundos para você pesquisar o que já viu", "Ativa as políticas que bloqueiam o Recall e desativa o recurso Recall do Windows. Pode pedir reinício.", "As capturas já salvas são apagadas e você perde a busca pelo que já viu na tela"],
            (Language::En, TweakId::DisableRecall) => ["A Copilot+ PC feature that saves snapshots of your screen every few seconds so you can search what you have seen", "Turns on the policies that block Recall and turns off the Recall Windows feature. It may need a restart.", "Snapshots already saved are deleted and you lose search over what you have seen on screen"],
            (Language::Es, TweakId::DisableRecall) => ["Función de los PC Copilot+ que guarda capturas de pantalla cada pocos segundos para que busques lo que ya viste", "Activa las directivas que bloquean Recall y desactiva la característica Recall de Windows. Puede pedir un reinicio.", "Las capturas ya guardadas se eliminan y pierdes la búsqueda de lo que viste en pantalla"],
            (Language::De, TweakId::DisableRecall) => ["Eine Funktion von Copilot+ PCs, die alle paar Sekunden Momentaufnahmen des Bildschirms speichert, damit Sie Gesehenes wiederfinden", "Aktiviert die Richtlinien, die Recall blockieren, und deaktiviert das Windows-Feature Recall. Eventuell ist ein Neustart nötig.", "Bereits gespeicherte Momentaufnahmen werden gelöscht und die Suche nach Gesehenem entfällt"],
            (Language::Ru, TweakId::DisableRecall) => ["Функция ПК Copilot+, которая каждые несколько секунд сохраняет снимки экрана, чтобы вы могли найти увиденное", "Включает политики, которые блокируют Recall, и отключает компонент Windows Recall. Может потребоваться перезагрузка.", "Уже сохранённые снимки удаляются, и поиск по увиденному на экране становится недоступен"],
            (Language::Zh, TweakId::DisableRecall) => ["Copilot+ 电脑的功能，每隔几秒保存屏幕快照，方便你搜索看过的内容", "启用阻止 Recall 的策略，并关闭 Windows 的 Recall 功能。可能需要重启。", "已保存的快照会被删除，你将无法再搜索屏幕上看过的内容"],
            (Language::PtBr, TweakId::DisableClickToDo) => ["Recurso de IA que sugere ações sobre textos e imagens da tela, como resumir, copiar texto e apagar objetos", "Ativa a política do Windows que desliga o Click to Do em todas as contas", "Você perde essas ações rápidas de IA sobre o que aparece na tela"],
            (Language::En, TweakId::DisableClickToDo) => ["An AI feature that suggests actions for text and images on screen, such as summarizing, copying text and erasing objects", "Turns on the Windows policy that switches off Click to Do for every account", "You lose these quick AI actions for what is on your screen"],
            (Language::Es, TweakId::DisableClickToDo) => ["Función de IA que sugiere acciones sobre textos e imágenes de la pantalla, como resumir, copiar texto y borrar objetos", "Activa la directiva de Windows que desactiva Click to Do en todas las cuentas", "Pierdes estas acciones rápidas de IA sobre lo que aparece en pantalla"],
            (Language::De, TweakId::DisableClickToDo) => ["Eine KI-Funktion, die Aktionen für Text und Bilder auf dem Bildschirm vorschlägt, etwa Zusammenfassen, Text kopieren und Objekte entfernen", "Aktiviert die Windows-Richtlinie, die Click to Do für alle Konten abschaltet", "Diese schnellen KI-Aktionen für Bildschirminhalte stehen nicht mehr zur Verfügung"],
            (Language::Ru, TweakId::DisableClickToDo) => ["ИИ-функция, которая предлагает действия с текстом и изображениями на экране, например пересказ, копирование текста и удаление объектов", "Включает политику Windows, которая отключает Click to Do для всех учётных записей", "Быстрые ИИ-действия с содержимым экрана станут недоступны"],
            (Language::Zh, TweakId::DisableClickToDo) => ["一项 AI 功能，可针对屏幕上的文字和图片建议操作，例如摘要、复制文字和擦除对象", "启用为所有账户关闭 Click to Do 的 Windows 策略", "你将无法再对屏幕内容使用这些快捷 AI 操作"],
            (Language::PtBr, TweakId::DisableEdgeCopilot) => ["A barra lateral do Microsoft Edge, onde ficam o botão do Copilot e outras ferramentas", "Ativa as políticas do Edge que escondem a barra lateral e o botão do Copilot", "As outras ferramentas da barra lateral também somem. O Edge passa a indicar que é gerenciado. Em contas pessoais o botão do Copilot pode continuar na barra de ferramentas."],
            (Language::En, TweakId::DisableEdgeCopilot) => ["The Microsoft Edge sidebar, which holds the Copilot button and other tools", "Turns on the Edge policies that hide the sidebar and the Copilot button", "The other sidebar tools disappear too. Edge shows that it is managed. With a personal account Edge may still show the Copilot button in the toolbar."],
            (Language::Es, TweakId::DisableEdgeCopilot) => ["La barra lateral de Microsoft Edge, donde están el botón de Copilot y otras herramientas", "Activa las directivas de Edge que ocultan la barra lateral y el botón de Copilot", "Las demás herramientas de la barra lateral también desaparecen. Edge indica que está administrado. Con una cuenta personal, Edge puede seguir mostrando el botón de Copilot en la barra de herramientas."],
            (Language::De, TweakId::DisableEdgeCopilot) => ["Die Seitenleiste von Microsoft Edge mit der Copilot-Schaltfläche und weiteren Tools", "Aktiviert die Edge-Richtlinien, die die Seitenleiste und die Copilot-Schaltfläche ausblenden", "Die anderen Tools der Seitenleiste verschwinden ebenfalls. Edge wird als verwaltet angezeigt. Mit einem persönlichen Konto kann Edge die Copilot-Schaltfläche weiterhin in der Symbolleiste anzeigen."],
            (Language::Ru, TweakId::DisableEdgeCopilot) => ["Боковая панель Microsoft Edge с кнопкой Copilot и другими инструментами", "Включает политики Edge, которые скрывают боковую панель и кнопку Copilot", "Остальные инструменты боковой панели тоже пропадут. В Edge появится пометка об управлении. С личной учётной записью Edge может по-прежнему показывать кнопку Copilot на панели инструментов."],
            (Language::Zh, TweakId::DisableEdgeCopilot) => ["Microsoft Edge 的边栏，Copilot 按钮和其他工具都在这里", "启用隐藏边栏和 Copilot 按钮的 Edge 策略", "边栏中的其他工具也会消失。Edge 会显示浏览器受管理。使用个人账户时，Edge 工具栏可能仍会显示 Copilot 按钮。"],
            (Language::PtBr, TweakId::UpdatesSafePause) => ["A mesma pausa de atualizações das Configurações, só que bem mais longa", "Estende a pausa do Windows Update por até dez anos e desliga a instalação automática por política", "O PC deixa de receber correções de segurança, drivers e recursos novos até você desligar a opção"],
            (Language::En, TweakId::UpdatesSafePause) => ["The same update pause found in Settings, only much longer", "Extends the Windows Update pause up to ten years and turns off automatic installs through policy", "The PC stops getting security fixes, drivers and new features until you turn this off"],
            (Language::Es, TweakId::UpdatesSafePause) => ["La misma pausa de actualizaciones de Configuración, pero mucho más larga", "Extiende la pausa de Windows Update hasta diez años y desactiva la instalación automática mediante directiva", "El PC deja de recibir correcciones de seguridad, controladores y funciones nuevas hasta que desactives la opción"],
            (Language::De, TweakId::UpdatesSafePause) => ["Dieselbe Update-Pause wie in den Einstellungen, nur viel länger", "Verlängert die Windows Update-Pause auf bis zu zehn Jahre und schaltet automatische Installationen per Richtlinie ab", "Der PC erhält keine Sicherheitskorrekturen, Treiber und neuen Funktionen mehr, bis Sie die Option ausschalten"],
            (Language::Ru, TweakId::UpdatesSafePause) => ["Та же приостановка обновлений, что и в Параметрах, только намного дольше", "Продлевает паузу Центра обновления Windows до десяти лет и отключает автоматическую установку через политику", "Компьютер перестаёт получать исправления безопасности, драйверы и новые функции, пока вы не отключите параметр"],
            (Language::Zh, TweakId::UpdatesSafePause) => ["与设置中的暂停更新相同，只是时间长得多", "将 Windows 更新的暂停延长至十年，并通过策略关闭自动安装", "在你关闭此选项前，电脑将收不到安全修复、驱动程序和新功能"],
            (Language::PtBr, TweakId::UpdatesFullBlock) => ["Bloqueio total do Windows Update pelos serviços do sistema", "Desativa os serviços wuauserv, UsoSvc e WaaSMedicSvc e as tarefas agendadas de atualização. Também ativa políticas que impedem a conexão com o Windows Update.", "Nenhuma atualização chega, nem as de segurança. A Microsoft Store e o app Xbox deixam de instalar e atualizar apps."],
            (Language::En, TweakId::UpdatesFullBlock) => ["A full Windows Update block through system services", "Disables the wuauserv, UsoSvc and WaaSMedicSvc services and the update scheduled tasks. It also turns on policies that stop connections to Windows Update.", "No updates arrive, not even security ones. The Microsoft Store and the Xbox app stop installing and updating apps."],
            (Language::Es, TweakId::UpdatesFullBlock) => ["Bloqueo total de Windows Update mediante los servicios del sistema", "Deshabilita los servicios wuauserv, UsoSvc y WaaSMedicSvc y las tareas programadas de actualización. También activa directivas que impiden conectarse a Windows Update.", "No llega ninguna actualización, ni siquiera las de seguridad. Microsoft Store y la app Xbox dejan de instalar y actualizar apps."],
            (Language::De, TweakId::UpdatesFullBlock) => ["Eine vollständige Sperre von Windows Update über Systemdienste", "Deaktiviert die Dienste wuauserv, UsoSvc und WaaSMedicSvc sowie die geplanten Update-Aufgaben. Außerdem aktiviert es Richtlinien, die Verbindungen zu Windows Update verhindern.", "Es kommen keine Updates mehr an, auch keine Sicherheitsupdates. Der Microsoft Store und die Xbox-App installieren und aktualisieren keine Apps mehr."],
            (Language::Ru, TweakId::UpdatesFullBlock) => ["Полная блокировка Центра обновления Windows через системные службы", "Отключает службы wuauserv, UsoSvc и WaaSMedicSvc и задания планировщика для обновлений. Также включает политики, которые запрещают подключение к Центру обновления Windows.", "Не приходят никакие обновления, даже обновления безопасности. Microsoft Store и приложение Xbox перестают устанавливать и обновлять приложения."],
            (Language::Zh, TweakId::UpdatesFullBlock) => ["通过系统服务完全阻止 Windows 更新", "禁用 wuauserv、UsoSvc 和 WaaSMedicSvc 服务以及更新计划任务。同时启用阻止连接 Windows 更新的策略。", "不会再收到任何更新，包括安全更新。Microsoft Store 和 Xbox 应用将无法安装和更新应用。"],
            (Language::PtBr, TweakId::DisableTelemetry) => ["Os dados de diagnóstico que o Windows envia à Microsoft sobre falhas e uso", "Define a política de dados de diagnóstico no nível mínimo e desativa os serviços DiagTrack e dmwappushservice. No Home e no Pro, o mínimo aceito é Obrigatório.", "O Programa Windows Insider deixa de funcionar e a Microsoft recebe menos dados para corrigir falhas do seu PC"],
            (Language::En, TweakId::DisableTelemetry) => ["The diagnostic data Windows sends to Microsoft about crashes and usage", "Sets the diagnostic data policy to the lowest level and disables the DiagTrack and dmwappushservice services. On Home and Pro, the lowest level allowed is Required.", "The Windows Insider Program stops working and Microsoft gets less data to fix problems on your PC"],
            (Language::Es, TweakId::DisableTelemetry) => ["Los datos de diagnóstico que Windows envía a Microsoft sobre errores y uso", "Fija la directiva de datos de diagnóstico en el nivel mínimo y deshabilita los servicios DiagTrack y dmwappushservice. En Home y Pro, el mínimo permitido es Obligatorio.", "El Programa Windows Insider deja de funcionar y Microsoft recibe menos datos para corregir fallos de tu PC"],
            (Language::De, TweakId::DisableTelemetry) => ["Die Diagnosedaten, die Windows über Abstürze und Nutzung an Microsoft sendet", "Setzt die Richtlinie für Diagnosedaten auf die niedrigste Stufe und deaktiviert die Dienste DiagTrack und dmwappushservice. Bei Home und Pro ist die niedrigste erlaubte Stufe Erforderlich.", "Das Windows-Insider-Programm funktioniert nicht mehr und Microsoft erhält weniger Daten, um Probleme Ihres PCs zu beheben"],
            (Language::Ru, TweakId::DisableTelemetry) => ["Диагностические данные о сбоях и использовании, которые Windows отправляет в Microsoft", "Устанавливает политику диагностических данных на минимальный уровень и отключает службы DiagTrack и dmwappushservice. В Home и Pro минимум ограничен обязательными данными.", "Программа предварительной оценки Windows перестаёт работать, а Microsoft получает меньше данных для исправления сбоев вашего ПК"],
            (Language::Zh, TweakId::DisableTelemetry) => ["Windows 发送给 Microsoft 的崩溃和使用诊断数据", "将诊断数据策略设为最低级别，并禁用 DiagTrack 和 dmwappushservice 服务。家庭版和专业版最低只能设为必需。", "Windows 预览体验计划将无法使用，Microsoft 用于修复你电脑问题的数据也会减少"],
            (Language::PtBr, TweakId::DisableAdvertisingId) => ["Um código único por conta que os apps usam para mostrar anúncios personalizados", "Ativa a política que desliga o ID de publicidade em todas as contas", "Nenhum. Os anúncios continuam aparecendo, só que sem personalização."],
            (Language::En, TweakId::DisableAdvertisingId) => ["A unique code per account that apps use to show personalized ads", "Turns on the policy that switches off the advertising ID for every account", "None. Ads still appear, just without personalization."],
            (Language::Es, TweakId::DisableAdvertisingId) => ["Un código único por cuenta que las apps usan para mostrar anuncios personalizados", "Activa la directiva que desactiva el ID de publicidad en todas las cuentas", "Ninguno. Los anuncios siguen apareciendo, pero sin personalizar."],
            (Language::De, TweakId::DisableAdvertisingId) => ["Ein eindeutiger Code pro Konto, mit dem Apps personalisierte Werbung anzeigen", "Aktiviert die Richtlinie, die die Werbe-ID für alle Konten abschaltet", "Keine. Werbung erscheint weiterhin, nur nicht mehr personalisiert."],
            (Language::Ru, TweakId::DisableAdvertisingId) => ["Уникальный код учётной записи, по которому приложения показывают персональную рекламу", "Включает политику, которая отключает рекламный идентификатор для всех учётных записей", "Нет. Реклама остаётся, но без персонализации."],
            (Language::Zh, TweakId::DisableAdvertisingId) => ["每个账户唯一的代码，应用用它显示个性化广告", "启用为所有账户关闭广告 ID 的策略", "没有。广告仍会出现，只是不再个性化。"],
            (Language::PtBr, TweakId::DisableActivityHistory) => ["O registro dos apps, arquivos e sites que você abre, usado para retomar tarefas", "Ativa as políticas que impedem o Windows de coletar, publicar e enviar o histórico de atividades", "A Linha do Tempo do Windows 10 fica vazia e retomar tarefas em outro dispositivo deixa de funcionar"],
            (Language::En, TweakId::DisableActivityHistory) => ["The record of apps, files and sites you open, used to pick up tasks again", "Turns on the policies that stop Windows from collecting, publishing and uploading activity history", "Timeline on Windows 10 stays empty and picking up tasks on another device stops working"],
            (Language::Es, TweakId::DisableActivityHistory) => ["El registro de las apps, archivos y sitios que abres, usado para retomar tareas", "Activa las directivas que impiden que Windows recopile, publique y envíe el historial de actividad", "La Escala de tiempo de Windows 10 queda vacía y retomar tareas en otro dispositivo deja de funcionar"],
            (Language::De, TweakId::DisableActivityHistory) => ["Die Aufzeichnung der Apps, Dateien und Websites, die Sie öffnen, um Aufgaben fortzusetzen", "Aktiviert die Richtlinien, die Windows am Sammeln, Veröffentlichen und Hochladen des Aktivitätsverlaufs hindern", "Die Zeitachse in Windows 10 bleibt leer und das Fortsetzen von Aufgaben auf anderen Geräten funktioniert nicht mehr"],
            (Language::Ru, TweakId::DisableActivityHistory) => ["Запись приложений, файлов и сайтов, которые вы открываете, чтобы продолжать работу", "Включает политики, которые запрещают Windows собирать, публиковать и отправлять журнал действий", "Временная шкала в Windows 10 остаётся пустой, а продолжить задачу на другом устройстве не получится"],
            (Language::Zh, TweakId::DisableActivityHistory) => ["记录你打开的应用、文件和网站，用于继续之前的任务", "启用阻止 Windows 收集、发布和上传活动历史记录的策略", "Windows 10 的时间线将为空，也无法在其他设备上继续任务"],
            (Language::PtBr, TweakId::DisableFeedback) => ["As notificações em que o Windows pede sua opinião sobre o sistema", "Ativa a política que esconde os pedidos de comentários e zera a frequência das pesquisas", "Nenhum. Você ainda pode enviar comentários pelo Hub de Feedback quando quiser."],
            (Language::En, TweakId::DisableFeedback) => ["The notifications where Windows asks for your opinion", "Turns on the policy that hides feedback requests and sets the survey frequency to never", "None. You can still send feedback through the Feedback Hub whenever you want."],
            (Language::Es, TweakId::DisableFeedback) => ["Las notificaciones en las que Windows te pide tu opinión", "Activa la directiva que oculta las solicitudes de comentarios y pone la frecuencia de encuestas en nunca", "Ninguno. Puedes seguir enviando comentarios desde el Centro de opiniones cuando quieras."],
            (Language::De, TweakId::DisableFeedback) => ["Die Benachrichtigungen, mit denen Windows nach Ihrer Meinung fragt", "Aktiviert die Richtlinie, die Feedbackanfragen ausblendet und die Umfragehäufigkeit auf nie setzt", "Keine. Über den Feedback-Hub können Sie weiterhin jederzeit Feedback senden."],
            (Language::Ru, TweakId::DisableFeedback) => ["Уведомления, в которых Windows спрашивает ваше мнение", "Включает политику, которая скрывает запросы отзывов и отключает опросы", "Нет. Отзыв по-прежнему можно отправить через Центр отзывов."],
            (Language::Zh, TweakId::DisableFeedback) => ["Windows 询问你意见的通知", "启用隐藏反馈请求并将调查频率设为从不的策略", "没有。你仍可随时通过反馈中心发送反馈。"],
            (Language::PtBr, TweakId::DisableTelemetryTasks) => ["Tarefas agendadas que analisam a compatibilidade do PC e enviam dados de uso à Microsoft", "Desativa o Microsoft Compatibility Appraiser, o ProgramDataUpdater e as tarefas do Programa de Aperfeiçoamento da Experiência do Usuário", "A checagem que avalia se o PC está pronto para uma nova versão do Windows fica desatualizada"],
            (Language::En, TweakId::DisableTelemetryTasks) => ["Scheduled tasks that check PC compatibility and send usage data to Microsoft", "Disables Microsoft Compatibility Appraiser, ProgramDataUpdater and the Customer Experience Improvement Program tasks", "The check that decides whether the PC is ready for a new Windows version goes out of date"],
            (Language::Es, TweakId::DisableTelemetryTasks) => ["Tareas programadas que analizan la compatibilidad del PC y envían datos de uso a Microsoft", "Deshabilita Microsoft Compatibility Appraiser, ProgramDataUpdater y las tareas del Programa para la mejora de la experiencia del cliente", "La comprobación que decide si el PC está listo para una nueva versión de Windows queda desactualizada"],
            (Language::De, TweakId::DisableTelemetryTasks) => ["Geplante Aufgaben, die die Kompatibilität des PCs prüfen und Nutzungsdaten an Microsoft senden", "Deaktiviert Microsoft Compatibility Appraiser, ProgramDataUpdater und die Aufgaben des Programms zur Verbesserung der Benutzerfreundlichkeit", "Die Prüfung, ob der PC für eine neue Windows-Version bereit ist, wird nicht mehr aktualisiert"],
            (Language::Ru, TweakId::DisableTelemetryTasks) => ["Задания планировщика, которые проверяют совместимость ПК и отправляют данные об использовании в Microsoft", "Отключает Microsoft Compatibility Appraiser, ProgramDataUpdater и задания программы улучшения качества программного обеспечения", "Проверка готовности ПК к новой версии Windows перестаёт обновляться"],
            (Language::Zh, TweakId::DisableTelemetryTasks) => ["检查电脑兼容性并向 Microsoft 发送使用数据的计划任务", "禁用 Microsoft Compatibility Appraiser、ProgramDataUpdater 和客户体验改善计划的任务", "判断电脑能否升级到新版 Windows 的检查将不再更新"],
            (Language::PtBr, TweakId::DisableWidgets) => ["O painel de widgets com notícias, clima e cotações que abre pela barra de tarefas", "Ativa as políticas que desligam o painel de widgets e as notícias da barra de tarefas", "O clima some da barra de tarefas e o painel de widgets deixa de abrir"],
            (Language::En, TweakId::DisableWidgets) => ["The widgets board with news, weather and stocks that opens from the taskbar", "Turns on the policies that switch off the widgets board and taskbar news", "The weather disappears from the taskbar and the widgets board no longer opens"],
            (Language::Es, TweakId::DisableWidgets) => ["El panel de widgets con noticias, tiempo y cotizaciones que se abre desde la barra de tareas", "Activa las directivas que desactivan el panel de widgets y las noticias de la barra de tareas", "El tiempo desaparece de la barra de tareas y el panel de widgets ya no se abre"],
            (Language::De, TweakId::DisableWidgets) => ["Das Widgets-Board mit Nachrichten, Wetter und Kursen, das sich über die Taskleiste öffnet", "Aktiviert die Richtlinien, die das Widgets-Board und die Nachrichten in der Taskleiste abschalten", "Das Wetter verschwindet aus der Taskleiste und das Widgets-Board öffnet sich nicht mehr"],
            (Language::Ru, TweakId::DisableWidgets) => ["Панель мини-приложений с новостями, погодой и котировками, которая открывается с панели задач", "Включает политики, которые отключают панель мини-приложений и новости на панели задач", "Погода пропадает с панели задач, а панель мини-приложений больше не открывается"],
            (Language::Zh, TweakId::DisableWidgets) => ["从任务栏打开的小组件面板，包含新闻、天气和股票", "启用关闭小组件面板和任务栏资讯的策略", "任务栏上的天气会消失，小组件面板也无法再打开"],
            (Language::PtBr, TweakId::DisableStartBingSearch) => ["Os resultados da web do Bing que aparecem quando você pesquisa no menu Iniciar", "Desliga as sugestões da web e o Bing na pesquisa do Windows da sua conta", "Pesquisas na internet não aparecem mais no menu Iniciar. Para buscar na web, use o navegador."],
            (Language::En, TweakId::DisableStartBingSearch) => ["The Bing web results that show up when you search from the Start menu", "Turns off web suggestions and Bing in Windows search for your account", "Web searches no longer show up in the Start menu. Use your browser to search the web."],
            (Language::Es, TweakId::DisableStartBingSearch) => ["Los resultados web de Bing que aparecen al buscar en el menú Inicio", "Desactiva las sugerencias web y Bing en la búsqueda de Windows de tu cuenta", "Las búsquedas en internet ya no aparecen en el menú Inicio. Para buscar en la web, usa el navegador."],
            (Language::De, TweakId::DisableStartBingSearch) => ["Die Bing-Webergebnisse, die bei der Suche im Startmenü erscheinen", "Schaltet Webvorschläge und Bing in der Windows-Suche für Ihr Konto ab", "Websuchen erscheinen nicht mehr im Startmenü. Nutzen Sie für die Websuche Ihren Browser."],
            (Language::Ru, TweakId::DisableStartBingSearch) => ["Результаты Bing из интернета, которые появляются при поиске в меню «Пуск»", "Отключает веб-предложения и Bing в поиске Windows для вашей учётной записи", "Результаты из интернета больше не появляются в меню «Пуск». Для поиска в сети используйте браузер."],
            (Language::Zh, TweakId::DisableStartBingSearch) => ["在开始菜单中搜索时出现的 Bing 网页结果", "为你的账户关闭 Windows 搜索中的网页建议和 Bing", "开始菜单不再显示网页搜索结果。如需搜索网页，请使用浏览器。"],
            (Language::PtBr, TweakId::ClassicContextMenu) => ["O menu completo do botão direito, como era no Windows 10", "Faz o Explorador abrir direto o menu clássico, sem passar por Mostrar mais opções", "O menu novo do Windows 11 deixa de aparecer. A mudança só vale depois de reiniciar o Explorador."],
            (Language::En, TweakId::ClassicContextMenu) => ["The full right-click menu, as it was in Windows 10", "Makes File Explorer open the classic menu right away, without going through Show more options", "The new Windows 11 menu no longer appears. The change only takes effect after restarting File Explorer."],
            (Language::Es, TweakId::ClassicContextMenu) => ["El menú contextual completo, como en Windows 10", "Hace que el Explorador abra directamente el menú clásico, sin pasar por Mostrar más opciones", "El menú nuevo de Windows 11 deja de aparecer. El cambio solo se aplica después de reiniciar el Explorador."],
            (Language::De, TweakId::ClassicContextMenu) => ["Das vollständige Kontextmenü wie unter Windows 10", "Lässt den Explorer sofort das klassische Menü öffnen, ohne den Umweg über Weitere Optionen anzeigen", "Das neue Menü von Windows 11 erscheint nicht mehr. Die Änderung greift erst nach einem Neustart des Explorers."],
            (Language::Ru, TweakId::ClassicContextMenu) => ["Полное контекстное меню, как в Windows 10", "Проводник сразу открывает классическое меню без пункта «Показать дополнительные параметры»", "Новое меню Windows 11 больше не появляется. Изменение вступит в силу после перезапуска Проводника."],
            (Language::Zh, TweakId::ClassicContextMenu) => ["完整的右键菜单，和 Windows 10 中一样", "让文件资源管理器直接打开经典菜单，无需点击显示更多选项", "Windows 11 的新菜单将不再出现。重启文件资源管理器后才会生效。"],
            (Language::PtBr, TweakId::DisableAdsAndSuggestions) => ["Apps sugeridos, dicas e anúncios do Windows no menu Iniciar, nas Configurações, na tela de bloqueio e no Explorador", "Desliga as sugestões do Windows, a instalação automática de apps promovidos e os anúncios no Explorador", "As dicas e curiosidades da tela de bloqueio também somem"],
            (Language::En, TweakId::DisableAdsAndSuggestions) => ["Suggested apps, tips and Windows ads in Start, Settings, the lock screen and File Explorer", "Turns off Windows suggestions, automatic installs of promoted apps and ads in File Explorer", "The tips and fun facts on the lock screen go away too"],
            (Language::Es, TweakId::DisableAdsAndSuggestions) => ["Apps sugeridas, consejos y anuncios de Windows en Inicio, Configuración, la pantalla de bloqueo y el Explorador", "Desactiva las sugerencias de Windows, la instalación automática de apps promocionadas y los anuncios del Explorador", "Los consejos y curiosidades de la pantalla de bloqueo también desaparecen"],
            (Language::De, TweakId::DisableAdsAndSuggestions) => ["Vorgeschlagene Apps, Tipps und Windows-Werbung in Start, Einstellungen, Sperrbildschirm und Explorer", "Schaltet Windows-Vorschläge, die automatische Installation beworbener Apps und Werbung im Explorer ab", "Auch Tipps und Wissenswertes auf dem Sperrbildschirm verschwinden"],
            (Language::Ru, TweakId::DisableAdsAndSuggestions) => ["Рекомендуемые приложения, советы и реклама Windows в меню «Пуск», Параметрах, на экране блокировки и в Проводнике", "Отключает предложения Windows, автоматическую установку продвигаемых приложений и рекламу в Проводнике", "Советы и интересные факты на экране блокировки тоже пропадают"],
            (Language::Zh, TweakId::DisableAdsAndSuggestions) => ["开始菜单、设置、锁屏和文件资源管理器中的推荐应用、提示和 Windows 广告", "关闭 Windows 建议、推广应用的自动安装和文件资源管理器中的广告", "锁屏上的提示和趣味知识也会消失"],
            (Language::PtBr, TweakId::DisableEdgeBackground) => ["Recursos do Edge que o deixam rodando escondido depois de fechado e já carregado ao ligar o PC", "Ativa as políticas do Edge que desligam o Aumento de inicialização e a execução em segundo plano", "O Edge demora um pouco mais para abrir. Notificações e extensões do Edge param quando ele está fechado. O Edge passa a indicar que é gerenciado."],
            (Language::En, TweakId::DisableEdgeBackground) => ["Edge features that keep it running hidden after you close it and preloaded when the PC starts", "Turns on the Edge policies that switch off Startup boost and background running", "Edge takes a little longer to open. Edge notifications and extensions stop while it is closed. Edge shows that it is managed."],
            (Language::Es, TweakId::DisableEdgeBackground) => ["Funciones de Edge que lo mantienen abierto en segundo plano al cerrarlo y precargado al iniciar el PC", "Activa las directivas de Edge que desactivan el Aumento de inicio y la ejecución en segundo plano", "Edge tarda un poco más en abrirse. Las notificaciones y extensiones de Edge se detienen mientras está cerrado. Edge indica que está administrado."],
            (Language::De, TweakId::DisableEdgeBackground) => ["Edge-Funktionen, die ihn nach dem Schließen verborgen weiterlaufen lassen und beim PC-Start vorladen", "Aktiviert die Edge-Richtlinien, die den Startboost und die Ausführung im Hintergrund abschalten", "Edge braucht etwas länger zum Öffnen. Edge-Benachrichtigungen und Erweiterungen stoppen, solange er geschlossen ist. Edge wird als verwaltet angezeigt."],
            (Language::Ru, TweakId::DisableEdgeBackground) => ["Функции Edge, из-за которых он работает скрыто после закрытия и загружается вместе с ПК", "Включает политики Edge, которые отключают ускорение запуска и работу в фоновом режиме", "Edge открывается чуть дольше. Уведомления и расширения Edge не работают, пока он закрыт. В Edge появляется пометка об управлении."],
            (Language::Zh, TweakId::DisableEdgeBackground) => ["让 Edge 关闭后仍在后台运行、开机时预先加载的功能", "启用关闭启动增强和后台运行的 Edge 策略", "Edge 打开会稍慢。Edge 关闭时，其通知和扩展将停止工作。Edge 会显示浏览器受管理。"],
            (Language::PtBr, TweakId::DisableSetupPrompts) => ["As telas de boas-vindas e os lembretes para concluir a configuração do Windows", "Desliga o lembrete para terminar de configurar o PC e a tela de boas-vindas que aparece depois de atualizações", "Você deixa de ver as novidades apresentadas depois de grandes atualizações"],
            (Language::En, TweakId::DisableSetupPrompts) => ["The welcome screens and reminders to finish setting up Windows", "Turns off the reminder to finish setting up your PC and the welcome screen shown after updates", "You no longer see the new feature tours shown after major updates"],
            (Language::Es, TweakId::DisableSetupPrompts) => ["Las pantallas de bienvenida y los recordatorios para terminar de configurar Windows", "Desactiva el recordatorio para terminar de configurar el PC y la pantalla de bienvenida tras las actualizaciones", "Dejas de ver las novedades que se presentan después de las actualizaciones grandes"],
            (Language::De, TweakId::DisableSetupPrompts) => ["Die Willkommensseiten und Erinnerungen, die Einrichtung von Windows abzuschließen", "Schaltet die Erinnerung zum Abschließen der Einrichtung und die Willkommensseite nach Updates ab", "Sie sehen die Vorstellung neuer Funktionen nach großen Updates nicht mehr"],
            (Language::Ru, TweakId::DisableSetupPrompts) => ["Экраны приветствия и напоминания о завершении настройки Windows", "Отключает напоминание о завершении настройки ПК и экран приветствия после обновлений", "Вы больше не увидите обзор новых функций после крупных обновлений"],
            (Language::Zh, TweakId::DisableSetupPrompts) => ["Windows 的欢迎屏幕和完成设置提醒", "关闭完成电脑设置的提醒和更新后的欢迎屏幕", "大型更新后将不再显示新功能介绍"],
            (Language::PtBr, TweakId::ShowFileExtensions) => ["O final do nome que indica o tipo do arquivo, como .exe, .pdf e .zip", "Faz o Explorador mostrar a extensão de todos os arquivos", "Ao renomear, cuidado para não apagar ou trocar a extensão sem querer"],
            (Language::En, TweakId::ShowFileExtensions) => ["The end of a file name that tells its type, such as .exe, .pdf and .zip", "Makes File Explorer show the extension of every file", "When renaming, take care not to delete or change the extension by accident"],
            (Language::Es, TweakId::ShowFileExtensions) => ["El final del nombre que indica el tipo de archivo, como .exe, .pdf y .zip", "Hace que el Explorador muestre la extensión de todos los archivos", "Al cambiar el nombre, ten cuidado de no borrar ni cambiar la extensión sin querer"],
            (Language::De, TweakId::ShowFileExtensions) => ["Das Ende eines Dateinamens, das den Typ angibt, etwa .exe, .pdf und .zip", "Lässt den Explorer die Erweiterung aller Dateien anzeigen", "Achten Sie beim Umbenennen darauf, die Erweiterung nicht versehentlich zu löschen oder zu ändern"],
            (Language::Ru, TweakId::ShowFileExtensions) => ["Окончание имени, которое указывает тип файла, например .exe, .pdf и .zip", "Проводник показывает расширения всех файлов", "При переименовании будьте внимательны, чтобы случайно не удалить или не изменить расширение"],
            (Language::Zh, TweakId::ShowFileExtensions) => ["文件名末尾表示文件类型的部分，例如 .exe、.pdf 和 .zip", "让文件资源管理器显示所有文件的扩展名", "重命名时要小心，避免误删或误改扩展名"],
            (Language::PtBr, TweakId::ExplorerThisPc) => ["A primeira tela que aparece quando você abre uma nova janela do Explorador", "Abre o Explorador em Este Computador, com suas unidades, em vez dos arquivos recentes", "Arquivos recentes e favoritos deixam de ser a primeira tela, mas continuam no painel lateral"],
            (Language::En, TweakId::ExplorerThisPc) => ["The first view you see when you open a new File Explorer window", "Opens File Explorer to This PC, with your drives, instead of recent files", "Recent and favorite files are no longer the first view, but they stay in the side pane"],
            (Language::Es, TweakId::ExplorerThisPc) => ["La primera vista que aparece al abrir una ventana nueva del Explorador", "Abre el Explorador en Este equipo, con tus unidades, en lugar de los archivos recientes", "Los archivos recientes y favoritos dejan de ser la primera vista, pero siguen en el panel lateral"],
            (Language::De, TweakId::ExplorerThisPc) => ["Die erste Ansicht, die beim Öffnen eines neuen Explorer-Fensters erscheint", "Öffnet den Explorer mit Dieser PC und Ihren Laufwerken statt mit den zuletzt verwendeten Dateien", "Zuletzt verwendete Dateien und Favoriten sind nicht mehr die erste Ansicht, bleiben aber im Navigationsbereich"],
            (Language::Ru, TweakId::ExplorerThisPc) => ["Первый экран, который появляется при открытии нового окна Проводника", "Открывает Проводник в разделе «Этот компьютер» с вашими дисками вместо последних файлов", "Последние и избранные файлы больше не показываются первыми, но остаются на боковой панели"],
            (Language::Zh, TweakId::ExplorerThisPc) => ["打开新的文件资源管理器窗口时首先看到的页面", "让文件资源管理器打开此电脑，显示你的驱动器，而不是最近使用的文件", "最近使用和收藏的文件不再首先显示，但仍保留在侧边栏中"],
            (Language::PtBr, TweakId::TaskbarEndTask) => ["A opção Finalizar tarefa no menu do botão direito dos apps na barra de tarefas", "Liga a opção Finalizar tarefa em Para desenvolvedores nas Configurações", "Fechar à força perde o que não foi salvo no app"],
            (Language::En, TweakId::TaskbarEndTask) => ["The End task option in the right-click menu of apps on the taskbar", "Turns on the End task option under For developers in Settings", "Force closing loses anything not saved in the app"],
            (Language::Es, TweakId::TaskbarEndTask) => ["La opción Finalizar tarea en el menú contextual de las apps de la barra de tareas", "Activa la opción Finalizar tarea de Para programadores en Configuración", "Al forzar el cierre se pierde lo que no se haya guardado en la app"],
            (Language::De, TweakId::TaskbarEndTask) => ["Die Option Task beenden im Kontextmenü von Apps in der Taskleiste", "Aktiviert die Option Task beenden unter Für Entwickler in den Einstellungen", "Beim erzwungenen Schließen geht alles Ungespeicherte in der App verloren"],
            (Language::Ru, TweakId::TaskbarEndTask) => ["Пункт «Завершить задачу» в контекстном меню приложений на панели задач", "Включает пункт «Завершить задачу» в разделе «Для разработчиков» в Параметрах", "При принудительном закрытии всё несохранённое в приложении пропадёт"],
            (Language::Zh, TweakId::TaskbarEndTask) => ["任务栏应用右键菜单中的结束任务选项", "打开设置中开发者选项下的结束任务", "强制关闭会丢失应用中未保存的内容"],
            (Language::PtBr, TweakId::CleanEdge) => ["O feed de notícias da nova aba, o assistente de compras e as recomendações do Edge", "Ativa as políticas do Edge que desligam o conteúdo da nova aba, as compras e as recomendações", "Cupons e comparação de preços deixam de aparecer. O Edge passa a indicar que é gerenciado."],
            (Language::En, TweakId::CleanEdge) => ["The new tab news feed, the shopping assistant and recommendations in Edge", "Turns on the Edge policies that switch off new tab content, shopping and recommendations", "Coupons and price comparison no longer appear. Edge shows that it is managed."],
            (Language::Es, TweakId::CleanEdge) => ["El contenido de noticias de la nueva pestaña, el asistente de compras y las recomendaciones de Edge", "Activa las directivas de Edge que desactivan el contenido de la nueva pestaña, las compras y las recomendaciones", "Los cupones y la comparación de precios dejan de aparecer. Edge indica que está administrado."],
            (Language::De, TweakId::CleanEdge) => ["Der Nachrichtenfeed auf neuen Tabs, der Shopping-Assistent und die Empfehlungen in Edge", "Aktiviert die Edge-Richtlinien, die Inhalte auf neuen Tabs, Shopping und Empfehlungen abschalten", "Gutscheine und Preisvergleiche erscheinen nicht mehr. Edge wird als verwaltet angezeigt."],
            (Language::Ru, TweakId::CleanEdge) => ["Лента новостей на новой вкладке, помощник по покупкам и рекомендации в Edge", "Включает политики Edge, которые отключают содержимое новой вкладки, покупки и рекомендации", "Купоны и сравнение цен больше не показываются. В Edge появляется пометка об управлении."],
            (Language::Zh, TweakId::CleanEdge) => ["Edge 新标签页的资讯流、购物助手和推荐", "启用关闭新标签页内容、购物和推荐的 Edge 策略", "优惠券和比价将不再出现。Edge 会显示浏览器受管理。"],
            (Language::PtBr, TweakId::ExcludeUpdateDrivers) => ["Os drivers que o Windows Update instala junto com as atualizações mensais", "Ativa a política que tira os drivers das atualizações de qualidade do Windows Update", "Drivers novos param de chegar pelo Windows Update. Atualize pela aba Drivers ou pelo site do fabricante."],
            (Language::En, TweakId::ExcludeUpdateDrivers) => ["The drivers Windows Update installs along with monthly updates", "Turns on the policy that leaves drivers out of Windows quality updates", "New drivers stop arriving through Windows Update. Update them from the Drivers tab or the maker's website."],
            (Language::Es, TweakId::ExcludeUpdateDrivers) => ["Los controladores que Windows Update instala junto con las actualizaciones mensuales", "Activa la directiva que excluye los controladores de las actualizaciones de calidad de Windows", "Los controladores nuevos dejan de llegar por Windows Update. Actualízalos desde la pestaña Controladores o la web del fabricante."],
            (Language::De, TweakId::ExcludeUpdateDrivers) => ["Die Treiber, die Windows Update mit den monatlichen Updates installiert", "Aktiviert die Richtlinie, die Treiber von Windows-Qualitätsupdates ausschließt", "Neue Treiber kommen nicht mehr über Windows Update. Aktualisieren Sie sie im Bereich Treiber oder über die Website des Herstellers."],
            (Language::Ru, TweakId::ExcludeUpdateDrivers) => ["Драйверы, которые Центр обновления Windows ставит вместе с ежемесячными обновлениями", "Включает политику, которая исключает драйверы из обновлений качества Windows", "Новые драйверы перестают приходить через Центр обновления Windows. Обновляйте их на вкладке Драйверы или на сайте производителя."],
            (Language::Zh, TweakId::ExcludeUpdateDrivers) => ["Windows 更新随每月更新一起安装的驱动程序", "启用从 Windows 质量更新中排除驱动程序的策略", "新驱动程序不再通过 Windows 更新推送。请在驱动程序页面或制造商网站上更新。"],
            (Language::PtBr, TweakId::DeferFeatureUpdates) => ["As atualizações de versão do Windows, como a passagem do 24H2 para o 25H2", "Ativa a política do Windows Update que adia novas versões por 90 dias", "Recursos novos do Windows chegam três meses depois"],
            (Language::En, TweakId::DeferFeatureUpdates) => ["Windows version updates, such as moving from 24H2 to 25H2", "Turns on the Windows Update policy that delays new versions by 90 days", "New Windows features arrive three months later"],
            (Language::Es, TweakId::DeferFeatureUpdates) => ["Las actualizaciones de versión de Windows, como pasar de 24H2 a 25H2", "Activa la directiva de Windows Update que aplaza las versiones nuevas 90 días", "Las funciones nuevas de Windows llegan tres meses después"],
            (Language::De, TweakId::DeferFeatureUpdates) => ["Funktionsupdates von Windows, etwa der Wechsel von 24H2 auf 25H2", "Aktiviert die Windows Update-Richtlinie, die neue Versionen um 90 Tage zurückstellt", "Neue Windows-Funktionen kommen drei Monate später"],
            (Language::Ru, TweakId::DeferFeatureUpdates) => ["Обновления версии Windows, например переход с 24H2 на 25H2", "Включает политику Центра обновления Windows, которая откладывает новые версии на 90 дней", "Новые функции Windows приходят на три месяца позже"],
            (Language::Zh, TweakId::DeferFeatureUpdates) => ["Windows 的版本更新，例如从 24H2 升级到 25H2", "启用将新版本推迟 90 天的 Windows 更新策略", "Windows 新功能会晚三个月到来"],
            (Language::PtBr, TweakId::RemoveOneDrive) => ["O serviço de nuvem da Microsoft que sincroniza seus arquivos", "Desinstala o OneDrive, bloqueia a sincronização por política e tira o atalho do painel do Explorador", "A sincronização para e arquivos que estavam só na nuvem não ficam no PC. Eles continuam no site do OneDrive."],
            (Language::En, TweakId::RemoveOneDrive) => ["Microsoft's cloud service that syncs your files", "Uninstalls OneDrive, blocks syncing through policy and removes its shortcut from the File Explorer pane", "Syncing stops and files that were only in the cloud are not kept on the PC. They stay on the OneDrive website."],
            (Language::Es, TweakId::RemoveOneDrive) => ["El servicio en la nube de Microsoft que sincroniza tus archivos", "Desinstala OneDrive, bloquea la sincronización mediante directiva y quita su acceso del panel del Explorador", "La sincronización se detiene y los archivos que solo estaban en la nube no quedan en el PC. Siguen en la web de OneDrive."],
            (Language::De, TweakId::RemoveOneDrive) => ["Der Cloud-Dienst von Microsoft, der Ihre Dateien synchronisiert", "Deinstalliert OneDrive, sperrt die Synchronisierung per Richtlinie und entfernt die Verknüpfung aus dem Navigationsbereich des Explorers", "Die Synchronisierung stoppt und Dateien, die nur in der Cloud lagen, sind nicht auf dem PC. Sie bleiben auf der OneDrive-Website."],
            (Language::Ru, TweakId::RemoveOneDrive) => ["Облачный сервис Microsoft, который синхронизирует ваши файлы", "Удаляет OneDrive, блокирует синхронизацию политикой и убирает его ярлык с панели Проводника", "Синхронизация останавливается, а файлы, которые были только в облаке, не сохраняются на ПК. Они остаются на сайте OneDrive."],
            (Language::Zh, TweakId::RemoveOneDrive) => ["Microsoft 用于同步文件的云服务", "卸载 OneDrive，通过策略阻止同步，并从文件资源管理器侧边栏移除其快捷方式", "同步会停止，仅存于云端的文件不会保留在电脑上。它们仍在 OneDrive 网站中。"],
            (Language::PtBr, TweakId::UltimatePerformancePlan) => ["Plano de energia do Windows feito para estações de trabalho, sem os atrasos da economia de energia", "Cria uma cópia do plano Desempenho Máximo e o ativa. Desligar a opção volta ao plano que você usava antes.", "O PC consome mais energia, esquenta mais e as ventoinhas giram mais. Em notebooks, a bateria dura bem menos."],
            (Language::En, TweakId::UltimatePerformancePlan) => ["A Windows power plan made for workstations, without power saving delays", "Creates a copy of the Ultimate Performance plan and turns it on. Turning this off goes back to the plan you used before.", "The PC uses more power, runs hotter and fans spin more. On laptops, the battery lasts much less."],
            (Language::Es, TweakId::UltimatePerformancePlan) => ["Un plan de energía de Windows pensado para estaciones de trabajo, sin los retrasos del ahorro de energía", "Crea una copia del plan Máximo rendimiento y lo activa. Al desactivar la opción vuelve al plan que usabas antes.", "El PC consume más energía, se calienta más y los ventiladores giran más. En portátiles, la batería dura mucho menos."],
            (Language::De, TweakId::UltimatePerformancePlan) => ["Ein Windows-Energiesparplan für Workstations, ohne Verzögerungen durch Energiesparen", "Erstellt eine Kopie des Plans Ultimative Leistung und aktiviert sie. Beim Ausschalten wird wieder Ihr vorheriger Plan aktiv.", "Der PC verbraucht mehr Strom, wird wärmer und die Lüfter drehen mehr. Bei Laptops hält der Akku deutlich kürzer."],
            (Language::Ru, TweakId::UltimatePerformancePlan) => ["Схема электропитания Windows для рабочих станций без задержек энергосбережения", "Создаёт копию схемы «Максимальная производительность» и включает её. При отключении возвращается схема, которая была до этого.", "ПК потребляет больше энергии, сильнее греется, а вентиляторы шумят больше. На ноутбуках батарея садится намного быстрее."],
            (Language::Zh, TweakId::UltimatePerformancePlan) => ["专为工作站设计的 Windows 电源计划，没有节能带来的延迟", "创建卓越性能计划的副本并启用。关闭此选项会恢复之前使用的计划。", "电脑耗电更多、发热更高，风扇转得更多。笔记本电脑的续航会明显缩短。"],
            (Language::PtBr, TweakId::EnableGameMode) => ["Recurso do Windows que dá prioridade ao jogo que está aberto", "Liga o Modo de Jogo, que evita instalações de drivers e avisos de reinício do Windows Update durante o jogo", "Programas pesados abertos junto com o jogo recebem menos prioridade"],
            (Language::En, TweakId::EnableGameMode) => ["A Windows feature that gives priority to the game you are playing", "Turns on Game Mode, which stops Windows Update from installing drivers and showing restart prompts while you play", "Heavy programs running alongside the game get less priority"],
            (Language::Es, TweakId::EnableGameMode) => ["Función de Windows que da prioridad al juego que está abierto", "Activa el Modo de juego, que evita que Windows Update instale controladores y muestre avisos de reinicio mientras juegas", "Los programas pesados abiertos junto al juego reciben menos prioridad"],
            (Language::De, TweakId::EnableGameMode) => ["Eine Windows-Funktion, die dem laufenden Spiel Vorrang gibt", "Aktiviert den Spielmodus, der verhindert, dass Windows Update beim Spielen Treiber installiert und Neustarthinweise zeigt", "Aufwendige Programme, die neben dem Spiel laufen, erhalten weniger Vorrang"],
            (Language::Ru, TweakId::EnableGameMode) => ["Функция Windows, которая отдаёт приоритет запущенной игре", "Включает Игровой режим, который не даёт Центру обновления Windows ставить драйверы и показывать запросы на перезагрузку во время игры", "Тяжёлые программы, запущенные вместе с игрой, получают меньший приоритет"],
            (Language::Zh, TweakId::EnableGameMode) => ["优先照顾当前运行游戏的 Windows 功能", "打开游戏模式，在游戏期间阻止 Windows 更新安装驱动程序和显示重启通知", "与游戏同时运行的大型程序优先级会降低"],
            (Language::PtBr, TweakId::DisableHibernation) => ["A hibernação salva o conteúdo da memória no disco para desligar o PC sem fechar nada", "Desliga a hibernação e apaga o arquivo hiberfil.sys, liberando vários GB no disco C", "A inicialização rápida também para de funcionar e o PC não hiberna mais com a bateria crítica"],
            (Language::En, TweakId::DisableHibernation) => ["Hibernation saves memory contents to disk so the PC can power off without closing anything", "Turns off hibernation and deletes hiberfil.sys, freeing several GB on drive C", "Fast startup stops working too and the PC no longer hibernates when the battery is critical"],
            (Language::Es, TweakId::DisableHibernation) => ["La hibernación guarda el contenido de la memoria en el disco para apagar el PC sin cerrar nada", "Desactiva la hibernación y borra el archivo hiberfil.sys, lo que libera varios GB en la unidad C", "El inicio rápido también deja de funcionar y el PC ya no hiberna cuando la batería está en nivel crítico"],
            (Language::De, TweakId::DisableHibernation) => ["Der Ruhezustand speichert den Arbeitsspeicher auf dem Datenträger, damit der PC ausgehen kann, ohne etwas zu schließen", "Schaltet den Ruhezustand ab und löscht hiberfil.sys, was mehrere GB auf Laufwerk C freigibt", "Auch der Schnellstart funktioniert nicht mehr und der PC wechselt bei kritischem Akkustand nicht mehr in den Ruhezustand"],
            (Language::Ru, TweakId::DisableHibernation) => ["Гибернация сохраняет содержимое памяти на диск, чтобы выключить ПК, ничего не закрывая", "Отключает гибернацию и удаляет файл hiberfil.sys, освобождая несколько ГБ на диске C", "Быстрый запуск тоже перестаёт работать, а ПК не уходит в гибернацию при критическом заряде батареи"],
            (Language::Zh, TweakId::DisableHibernation) => ["休眠会把内存内容保存到磁盘，让电脑无需关闭任何程序即可断电", "关闭休眠并删除 hiberfil.sys 文件，释放 C 盘数 GB 空间", "快速启动也会失效，电池电量严重不足时电脑不再进入休眠"],
            (Language::PtBr, TweakId::DisableFastStartup) => ["A inicialização rápida salva parte do Windows no disco ao desligar para o PC ligar mais rápido", "Desliga a inicialização rápida para o PC desligar por completo", "O PC demora alguns segundos a mais para ligar"],
            (Language::En, TweakId::DisableFastStartup) => ["Fast startup saves part of Windows to disk at shutdown so the PC starts faster", "Turns off fast startup so the PC shuts down completely", "The PC takes a few more seconds to start"],
            (Language::Es, TweakId::DisableFastStartup) => ["El inicio rápido guarda parte de Windows en el disco al apagar para que el PC arranque más rápido", "Desactiva el inicio rápido para que el PC se apague por completo", "El PC tarda unos segundos más en arrancar"],
            (Language::De, TweakId::DisableFastStartup) => ["Der Schnellstart speichert beim Herunterfahren einen Teil von Windows auf dem Datenträger, damit der PC schneller startet", "Schaltet den Schnellstart ab, damit der PC vollständig herunterfährt", "Der PC braucht ein paar Sekunden länger zum Starten"],
            (Language::Ru, TweakId::DisableFastStartup) => ["Быстрый запуск при выключении сохраняет часть Windows на диск, чтобы ПК включался быстрее", "Отключает быстрый запуск, чтобы ПК выключался полностью", "ПК включается на несколько секунд дольше"],
            (Language::Zh, TweakId::DisableFastStartup) => ["快速启动会在关机时把部分 Windows 保存到磁盘，让电脑开机更快", "关闭快速启动，让电脑完全关机", "电脑开机会多花几秒"],
            (Language::PtBr, TweakId::DisableBackgroundApps) => ["Apps da Microsoft Store que continuam rodando mesmo depois de fechados", "Ativa a política que impede todos os apps da Store de rodar em segundo plano. Programas tradicionais não mudam.", "Notificações e sincronização desses apps podem atrasar ou só funcionar com o app aberto"],
            (Language::En, TweakId::DisableBackgroundApps) => ["Microsoft Store apps that keep running even after you close them", "Turns on the policy that stops every Store app from running in the background. Classic desktop programs are not affected.", "Notifications and syncing from these apps may be delayed or only work while the app is open"],
            (Language::Es, TweakId::DisableBackgroundApps) => ["Apps de Microsoft Store que siguen ejecutándose incluso después de cerrarlas", "Activa la directiva que impide que todas las apps de la Store se ejecuten en segundo plano. Los programas clásicos no cambian.", "Las notificaciones y la sincronización de estas apps pueden retrasarse o funcionar solo con la app abierta"],
            (Language::De, TweakId::DisableBackgroundApps) => ["Apps aus dem Microsoft Store, die auch nach dem Schließen weiterlaufen", "Aktiviert die Richtlinie, die allen Store-Apps die Ausführung im Hintergrund verbietet. Klassische Desktopprogramme sind nicht betroffen.", "Benachrichtigungen und Synchronisierung dieser Apps können sich verzögern oder nur bei geöffneter App funktionieren"],
            (Language::Ru, TweakId::DisableBackgroundApps) => ["Приложения из Microsoft Store, которые продолжают работать даже после закрытия", "Включает политику, которая запрещает всем приложениям из Store работать в фоне. Классические программы не затрагиваются.", "Уведомления и синхронизация этих приложений могут задерживаться или работать только при открытом приложении"],
            (Language::Zh, TweakId::DisableBackgroundApps) => ["关闭后仍在运行的 Microsoft Store 应用", "启用禁止所有 Store 应用在后台运行的策略。传统桌面程序不受影响。", "这些应用的通知和同步可能延迟，或只在应用打开时才工作"],
            (Language::PtBr, TweakId::DisableSysMain) => ["O SysMain, antigo Superfetch, carrega na memória os apps que você mais usa para abrirem mais rápido", "Para o serviço SysMain e o deixa desativado", "Os apps podem abrir mais devagar, principalmente em HD. O ReadyBoost para de funcionar."],
            (Language::En, TweakId::DisableSysMain) => ["SysMain, formerly Superfetch, preloads your most used apps into memory so they open faster", "Stops the SysMain service and keeps it disabled", "Apps may open more slowly, mainly on hard drives. ReadyBoost stops working."],
            (Language::Es, TweakId::DisableSysMain) => ["SysMain, antes Superfetch, carga en memoria las apps que más usas para que abran más rápido", "Detiene el servicio SysMain y lo deja deshabilitado", "Las apps pueden abrir más lento, sobre todo en discos duros. ReadyBoost deja de funcionar."],
            (Language::De, TweakId::DisableSysMain) => ["SysMain, früher Superfetch, lädt Ihre meistgenutzten Apps vorab in den Arbeitsspeicher, damit sie schneller starten", "Beendet den Dienst SysMain und lässt ihn deaktiviert", "Apps können langsamer starten, vor allem auf Festplatten. ReadyBoost funktioniert nicht mehr."],
            (Language::Ru, TweakId::DisableSysMain) => ["SysMain, ранее Superfetch, заранее загружает в память часто используемые приложения, чтобы они открывались быстрее", "Останавливает службу SysMain и оставляет её отключённой", "Приложения могут открываться медленнее, особенно на HDD. ReadyBoost перестаёт работать."],
            (Language::Zh, TweakId::DisableSysMain) => ["SysMain 即以前的 Superfetch，会把常用应用预先载入内存，让它们打开更快", "停止 SysMain 服务并保持禁用", "应用可能打开得更慢，机械硬盘上尤其明显。ReadyBoost 将无法使用。"],
            (Language::PtBr, TweakId::DisableDeliveryOptP2p) => ["A Otimização de Entrega troca partes das atualizações com outros PCs pela rede e pela internet", "Ativa a política que desliga essa troca. Tudo passa a ser baixado direto dos servidores da Microsoft.", "Em casas com vários PCs, cada um baixa as atualizações inteiras por conta própria"],
            (Language::En, TweakId::DisableDeliveryOptP2p) => ["Delivery Optimization shares pieces of updates with other PCs on your network and the internet", "Turns on the policy that switches off this sharing. Everything downloads straight from Microsoft servers.", "In homes with several PCs, each one downloads full updates on its own"],
            (Language::Es, TweakId::DisableDeliveryOptP2p) => ["La Optimización de distribución comparte partes de las actualizaciones con otros PC de la red y de internet", "Activa la directiva que desactiva ese intercambio. Todo se descarga directamente de los servidores de Microsoft.", "En casas con varios PC, cada uno descarga las actualizaciones completas por su cuenta"],
            (Language::De, TweakId::DisableDeliveryOptP2p) => ["Die Übermittlungsoptimierung teilt Teile von Updates mit anderen PCs im Netzwerk und im Internet", "Aktiviert die Richtlinie, die dieses Teilen abschaltet. Alles wird direkt von Microsoft-Servern geladen.", "Bei mehreren PCs im Haushalt lädt jeder die vollständigen Updates selbst herunter"],
            (Language::Ru, TweakId::DisableDeliveryOptP2p) => ["Оптимизация доставки обменивается частями обновлений с другими ПК в сети и в интернете", "Включает политику, которая отключает этот обмен. Всё скачивается напрямую с серверов Microsoft.", "Если дома несколько ПК, каждый скачивает обновления целиком сам"],
            (Language::Zh, TweakId::DisableDeliveryOptP2p) => ["传递优化会与局域网和互联网上的其他电脑交换更新片段", "启用关闭这种交换的策略。所有内容都直接从 Microsoft 服务器下载。", "家中有多台电脑时，每台都要各自下载完整更新"],
            (Language::PtBr, TweakId::RemoveDefenderFull) => ["O antivírus nativo do Windows, que fica sempre ativo em segundo plano", "Renomeia os arquivos do Defender, remove serviços, drivers e tarefas e desliga os alertas da Segurança do Windows e o Controle inteligente de aplicativos. Reinicie o PC para concluir.", "O PC fica sem antivírus. Com a Proteção contra adulteração ligada nada é alterado, e o botão de desfazer restaura o backup."],
            (Language::En, TweakId::RemoveDefenderFull) => ["The antivirus built into Windows, which is always running in the background", "Renames the Defender files, removes services, drivers and tasks and turns off Windows Security alerts and Smart App Control. Restart the PC to finish.", "The PC has no antivirus. With Tamper Protection on nothing is changed, and the undo button restores the backup."],
            (Language::Es, TweakId::RemoveDefenderFull) => ["El antivirus propio de Windows, que siempre está activo en segundo plano", "Cambia el nombre de los archivos de Defender, quita servicios, controladores y tareas y desactiva las alertas de Seguridad de Windows y el Control de aplicaciones inteligente. Reinicia el PC para terminar.", "El PC queda sin antivirus. Con la Protección contra alteraciones activada no se cambia nada, y el botón de deshacer restaura la copia de seguridad."],
            (Language::De, TweakId::RemoveDefenderFull) => ["Der in Windows integrierte Virenschutz, der immer im Hintergrund läuft", "Benennt die Defender-Dateien um, entfernt Dienste, Treiber und Aufgaben und schaltet die Warnungen der Windows-Sicherheit sowie die intelligente App-Steuerung aus. Starten Sie den PC neu, um abzuschließen.", "Der PC hat keinen Virenschutz. Bei aktivem Manipulationsschutz wird nichts geändert, und die Schaltfläche zum Rückgängigmachen stellt die Sicherung wieder her."],
            (Language::Ru, TweakId::RemoveDefenderFull) => ["Встроенный антивирус Windows, который всегда работает в фоне", "Переименовывает файлы Defender, удаляет службы, драйверы и задачи и отключает уведомления Безопасности Windows и интеллектуальный контроль приложений. Перезагрузите ПК для завершения.", "ПК остаётся без антивируса. При включённой защите от подделки ничего не меняется, а кнопка отмены восстанавливает резервную копию."],
            (Language::Zh, TweakId::RemoveDefenderFull) => ["Windows 自带的防病毒组件，始终在后台运行", "重命名 Defender 文件，删除服务、驱动和计划任务，并关闭 Windows 安全中心的警报和智能应用控制。重启电脑即可完成。", "电脑将没有防病毒保护。开启篡改防护时不会做任何更改，撤销按钮可恢复备份。"],
        })
    }

    fn dns_cons(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Nomes internos da rede da empresa e filtros do provedor, como controle parental, podem parar de funcionar",
            Language::En => "Internal company network names and provider filters, such as parental controls, may stop working",
            Language::Es => "Los nombres internos de la red de empresa y los filtros del proveedor, como el control parental, pueden dejar de funcionar",
            Language::De => "Interne Namen im Firmennetz und Filter des Anbieters, etwa Jugendschutz, funktionieren eventuell nicht mehr",
            Language::Ru => "Внутренние имена корпоративной сети и фильтры провайдера, например родительский контроль, могут перестать работать",
            Language::Zh => "公司内网名称和运营商过滤功能，例如家长控制，可能无法使用",
        }
    }

    pub fn dns_info(&self) -> [(&'static str, &'static str); 3] {
        let cons = self.dns_cons();
        self.info_sections(match self.lang {
            Language::PtBr => ["O DNS traduz o nome dos sites em endereços que o PC consegue acessar", "Troca o servidor DNS de todos os adaptadores de rede ativos. Original volta ao que havia antes da primeira troca.", cons],
            Language::En => ["DNS turns site names into addresses your PC can reach", "Changes the DNS server of every active network adapter. Original goes back to what was set before the first change.", cons],
            Language::Es => ["El DNS convierte los nombres de los sitios en direcciones a las que el PC puede acceder", "Cambia el servidor DNS de todos los adaptadores de red activos. Original vuelve a lo que había antes del primer cambio.", cons],
            Language::De => ["DNS übersetzt Website-Namen in Adressen, die Ihr PC erreichen kann", "Ändert den DNS-Server aller aktiven Netzwerkadapter. Original stellt den Stand vor der ersten Änderung wieder her.", cons],
            Language::Ru => ["DNS превращает имена сайтов в адреса, к которым может подключиться ПК", "Меняет DNS-сервер на всех активных сетевых адаптерах. Кнопка «Исходный» возвращает то, что было до первого изменения.", cons],
            Language::Zh => ["DNS 把网站名称转换成电脑可以访问的地址", "更改所有活动网络适配器的 DNS 服务器。“原始”会恢复首次更改前的设置。", cons],
        })
    }

    pub fn action_info(&self, action: ActionId) -> [(&'static str, &'static str); 3] {
        let dns_does = match self.lang {
            Language::PtBr => "Troca o DNS IPv4 e IPv6 de todos os adaptadores de rede ativos",
            Language::En => "Changes the IPv4 and IPv6 DNS of every active network adapter",
            Language::Es => "Cambia el DNS IPv4 e IPv6 de todos los adaptadores de red activos",
            Language::De => "Ändert den IPv4- und IPv6-DNS aller aktiven Netzwerkadapter",
            Language::Ru => "Меняет DNS IPv4 и IPv6 на всех активных сетевых адаптерах",
            Language::Zh => "更改所有活动网络适配器的 IPv4 和 IPv6 DNS",
        };
        let dns_cons = self.dns_cons();
        self.info_sections(match (self.lang, action) {
            (Language::PtBr, ActionId::CleanTempFiles) => ["Arquivos temporários que programas e o Windows criam e nem sempre apagam", "Apaga o conteúdo da pasta Temp da sua conta e da pasta Temp do Windows. Arquivos em uso são pulados.", "Uma instalação em andamento pode falhar. Feche os instaladores antes."],
            (Language::En, ActionId::CleanTempFiles) => ["Temporary files that programs and Windows create and do not always delete", "Deletes the contents of your account's Temp folder and the Windows Temp folder. Files in use are skipped.", "An installation in progress may fail. Close installers first."],
            (Language::Es, ActionId::CleanTempFiles) => ["Archivos temporales que los programas y Windows crean y no siempre borran", "Borra el contenido de la carpeta Temp de tu cuenta y de la carpeta Temp de Windows. Los archivos en uso se omiten.", "Una instalación en curso puede fallar. Cierra los instaladores antes."],
            (Language::De, ActionId::CleanTempFiles) => ["Temporäre Dateien, die Programme und Windows anlegen und nicht immer löschen", "Löscht den Inhalt des Temp-Ordners Ihres Kontos und des Windows-Temp-Ordners. Dateien in Verwendung werden übersprungen.", "Eine laufende Installation kann fehlschlagen. Schließen Sie Installationsprogramme vorher."],
            (Language::Ru, ActionId::CleanTempFiles) => ["Временные файлы, которые программы и Windows создают и не всегда удаляют", "Удаляет содержимое папки Temp вашей учётной записи и папки Temp Windows. Используемые файлы пропускаются.", "Установка, которая идёт в этот момент, может сорваться. Сначала закройте установщики."],
            (Language::Zh, ActionId::CleanTempFiles) => ["程序和 Windows 创建后不一定会删除的临时文件", "删除你账户的 Temp 文件夹和 Windows Temp 文件夹中的内容。正在使用的文件会被跳过。", "正在进行的安装可能会失败。请先关闭安装程序。"],
            (Language::PtBr, ActionId::CleanUpdateCache) => ["Os arquivos que o Windows Update já baixou e guarda para instalar", "Para o Windows Update e o BITS, apaga a pasta SoftwareDistribution\\Download e religa os serviços que estavam habilitados", "Atualizações baixadas e ainda não instaladas precisam ser baixadas de novo"],
            (Language::En, ActionId::CleanUpdateCache) => ["The files Windows Update has already downloaded and keeps for installing", "Stops Windows Update and BITS, deletes the SoftwareDistribution\\Download folder and restarts the services that were enabled", "Updates that were downloaded but not yet installed have to be downloaded again"],
            (Language::Es, ActionId::CleanUpdateCache) => ["Los archivos que Windows Update ya descargó y guarda para instalar", "Detiene Windows Update y BITS, borra la carpeta SoftwareDistribution\\Download y vuelve a iniciar los servicios que estaban habilitados", "Las actualizaciones descargadas y aún no instaladas tienen que descargarse de nuevo"],
            (Language::De, ActionId::CleanUpdateCache) => ["Die Dateien, die Windows Update bereits heruntergeladen hat und zur Installation aufbewahrt", "Beendet Windows Update und BITS, löscht den Ordner SoftwareDistribution\\Download und startet die Dienste wieder, sofern sie aktiviert waren", "Heruntergeladene, noch nicht installierte Updates müssen erneut heruntergeladen werden"],
            (Language::Ru, ActionId::CleanUpdateCache) => ["Файлы, которые Центр обновления Windows уже скачал и хранит для установки", "Останавливает Центр обновления Windows и BITS, удаляет папку SoftwareDistribution\\Download и снова запускает службы, если они были включены", "Скачанные, но ещё не установленные обновления придётся скачать заново"],
            (Language::Zh, ActionId::CleanUpdateCache) => ["Windows 更新已下载并留待安装的文件", "停止 Windows 更新和 BITS，删除 SoftwareDistribution\\Download 文件夹，然后重新启动原本已启用的服务", "已下载但尚未安装的更新需要重新下载"],
            (Language::PtBr, ActionId::EmptyRecycleBin) => ["Os arquivos apagados que ainda podem ser recuperados", "Apaga de vez tudo o que está na Lixeira de todas as unidades", "Não dá para recuperar os arquivos depois"],
            (Language::En, ActionId::EmptyRecycleBin) => ["Deleted files that can still be recovered", "Permanently deletes everything in the Recycle Bin on every drive", "The files cannot be recovered afterwards"],
            (Language::Es, ActionId::EmptyRecycleBin) => ["Los archivos eliminados que todavía se pueden recuperar", "Borra para siempre todo lo que hay en la Papelera de reciclaje de todas las unidades", "Después no se pueden recuperar los archivos"],
            (Language::De, ActionId::EmptyRecycleBin) => ["Gelöschte Dateien, die sich noch wiederherstellen lassen", "Löscht alles im Papierkorb aller Laufwerke endgültig", "Die Dateien lassen sich danach nicht wiederherstellen"],
            (Language::Ru, ActionId::EmptyRecycleBin) => ["Удалённые файлы, которые ещё можно восстановить", "Безвозвратно удаляет всё из Корзины на всех дисках", "Восстановить файлы потом будет нельзя"],
            (Language::Zh, ActionId::EmptyRecycleBin) => ["已删除但仍可恢复的文件", "永久删除所有驱动器回收站中的全部内容", "之后无法再恢复这些文件"],
            (Language::PtBr, ActionId::CleanupWinSxs) => ["O WinSxS guarda versões antigas de componentes do Windows que foram substituídas por atualizações", "Executa a limpeza de componentes do DISM, que apaga na hora as versões antigas que não são mais necessárias", "Pode levar vários minutos e deixar o PC lento enquanto roda"],
            (Language::En, ActionId::CleanupWinSxs) => ["WinSxS keeps old versions of Windows components that updates have replaced", "Runs the DISM component cleanup, which right away deletes old versions that are no longer needed", "It can take several minutes and slow the PC down while it runs"],
            (Language::Es, ActionId::CleanupWinSxs) => ["WinSxS guarda versiones antiguas de componentes de Windows que las actualizaciones reemplazaron", "Ejecuta la limpieza de componentes de DISM, que borra al momento las versiones antiguas que ya no hacen falta", "Puede tardar varios minutos y ralentizar el PC mientras se ejecuta"],
            (Language::De, ActionId::CleanupWinSxs) => ["WinSxS bewahrt alte Versionen von Windows-Komponenten auf, die durch Updates ersetzt wurden", "Führt die Komponentenbereinigung von DISM aus, die nicht mehr benötigte alte Versionen sofort löscht", "Das kann mehrere Minuten dauern und den PC währenddessen verlangsamen"],
            (Language::Ru, ActionId::CleanupWinSxs) => ["WinSxS хранит старые версии компонентов Windows, заменённые обновлениями", "Запускает очистку компонентов DISM, которая сразу удаляет ненужные старые версии", "Это может занять несколько минут и замедлить ПК во время работы"],
            (Language::Zh, ActionId::CleanupWinSxs) => ["WinSxS 保存被更新替换的 Windows 组件旧版本", "运行 DISM 组件清理，立即删除不再需要的旧版本", "可能需要几分钟，运行期间电脑会变慢"],
            (Language::PtBr, ActionId::CreateRestorePoint) => ["Uma cópia das configurações, programas e drivers do Windows para voltar a esse estado se algo der errado", "Liga a Proteção do Sistema no disco do Windows, se estiver desligada, e cria um ponto de restauração", "Ocupa espaço no disco. Seus arquivos pessoais não entram no ponto de restauração."],
            (Language::En, ActionId::CreateRestorePoint) => ["A snapshot of Windows settings, programs and drivers to go back to if something goes wrong", "Turns on System Protection for the Windows drive if it is off and creates a restore point", "It takes up disk space. Your personal files are not included in the restore point."],
            (Language::Es, ActionId::CreateRestorePoint) => ["Una copia de la configuración, los programas y los controladores de Windows para volver a ese estado si algo sale mal", "Activa la Protección del sistema en la unidad de Windows si está desactivada y crea un punto de restauración", "Ocupa espacio en el disco. Tus archivos personales no se incluyen en el punto de restauración."],
            (Language::De, ActionId::CreateRestorePoint) => ["Eine Sicherung von Windows-Einstellungen, Programmen und Treibern, zu der Sie zurückkehren können, wenn etwas schiefgeht", "Aktiviert den Computerschutz für das Windows-Laufwerk, falls er aus ist, und erstellt einen Wiederherstellungspunkt", "Belegt Speicherplatz. Ihre persönlichen Dateien sind im Wiederherstellungspunkt nicht enthalten."],
            (Language::Ru, ActionId::CreateRestorePoint) => ["Снимок параметров, программ и драйверов Windows, к которому можно вернуться, если что-то пойдёт не так", "Включает защиту системы для диска Windows, если она выключена, и создаёт точку восстановления", "Занимает место на диске. Личные файлы в точку восстановления не входят."],
            (Language::Zh, ActionId::CreateRestorePoint) => ["Windows 设置、程序和驱动程序的快照，出问题时可以恢复到这个状态", "如果 Windows 所在驱动器的系统保护已关闭，会先打开，然后创建还原点", "会占用磁盘空间。你的个人文件不包含在还原点中。"],
            (Language::PtBr, ActionId::RemoveBloatwareAppx) => ["Apps que vêm instalados de fábrica, como Clipchamp, Solitaire, Teams e To Do", "Desinstala os apps que você selecionar. Por padrão, a remoção vale só para sua conta.", "Para usar de novo, instale pela Microsoft Store. Grandes atualizações do Windows podem trazer alguns de volta."],
            (Language::En, ActionId::RemoveBloatwareAppx) => ["Apps that come preinstalled, such as Clipchamp, Solitaire, Teams and To Do", "Uninstalls the apps you select. By default, removal only applies to your account.", "To use one again, install it from the Microsoft Store. Major Windows updates may bring some back."],
            (Language::Es, ActionId::RemoveBloatwareAppx) => ["Apps que vienen preinstaladas, como Clipchamp, Solitaire, Teams y To Do", "Desinstala las apps que selecciones. De forma predeterminada, solo se quitan de tu cuenta.", "Para volver a usarlas, instálalas desde Microsoft Store. Las actualizaciones grandes de Windows pueden traer algunas de vuelta."],
            (Language::De, ActionId::RemoveBloatwareAppx) => ["Vorinstallierte Apps wie Clipchamp, Solitaire, Teams und To Do", "Deinstalliert die Apps, die Sie auswählen. Standardmäßig gilt das nur für Ihr Konto.", "Um eine App wieder zu nutzen, installieren Sie sie aus dem Microsoft Store. Große Windows-Updates können einige zurückbringen."],
            (Language::Ru, ActionId::RemoveBloatwareAppx) => ["Предустановленные приложения, например Clipchamp, Solitaire, Teams и To Do", "Удаляет выбранные приложения. По умолчанию только из вашей учётной записи.", "Чтобы снова пользоваться приложением, установите его из Microsoft Store. Крупные обновления Windows могут вернуть некоторые из них."],
            (Language::Zh, ActionId::RemoveBloatwareAppx) => ["预装的应用，例如 Clipchamp、Solitaire、Teams 和 To Do", "卸载你选择的应用。默认只从你的账户中移除。", "如需再次使用，请从 Microsoft Store 安装。Windows 大型更新可能会让其中一些应用重新出现。"],
            (Language::PtBr, ActionId::FlushDns) => ["O cache DNS guarda os endereços dos sites que você já visitou", "Apaga o cache DNS do Windows para os endereços serem buscados de novo", "O primeiro acesso a cada site pode levar um instante a mais"],
            (Language::En, ActionId::FlushDns) => ["The DNS cache keeps the addresses of sites you have visited", "Clears the Windows DNS cache so addresses are looked up again", "The first visit to each site may take a moment longer"],
            (Language::Es, ActionId::FlushDns) => ["La caché DNS guarda las direcciones de los sitios que ya visitaste", "Borra la caché DNS de Windows para que las direcciones se busquen de nuevo", "La primera visita a cada sitio puede tardar un instante más"],
            (Language::De, ActionId::FlushDns) => ["Der DNS-Cache speichert die Adressen von Websites, die Sie besucht haben", "Leert den DNS-Cache von Windows, damit Adressen neu abgefragt werden", "Der erste Aufruf jeder Website kann einen Moment länger dauern"],
            (Language::Ru, ActionId::FlushDns) => ["Кэш DNS хранит адреса сайтов, которые вы уже посещали", "Очищает кэш DNS Windows, чтобы адреса запрашивались заново", "Первое открытие каждого сайта может занять чуть больше времени"],
            (Language::Zh, ActionId::FlushDns) => ["DNS 缓存保存你访问过的网站地址", "清除 Windows 的 DNS 缓存，让地址重新解析", "每个网站第一次打开可能稍慢"],
            (Language::PtBr, ActionId::ResetNetworkStack) => ["O Winsock e o TCP/IP são a base das conexões de rede do Windows", "Restaura o Winsock e o TCP/IP ao padrão para corrigir conexões quebradas", "Precisa reiniciar o PC. O IP fixo é apagado e VPNs podem precisar ser reinstaladas."],
            (Language::En, ActionId::ResetNetworkStack) => ["Winsock and TCP/IP are the foundation of network connections in Windows", "Resets Winsock and TCP/IP to their defaults to fix broken connections", "The PC needs a restart. A static IP is erased and VPNs may need to be reinstalled."],
            (Language::Es, ActionId::ResetNetworkStack) => ["Winsock y TCP/IP son la base de las conexiones de red de Windows", "Restablece Winsock y TCP/IP a sus valores predeterminados para corregir conexiones rotas", "Hay que reiniciar el PC. La IP fija se borra y puede que tengas que reinstalar las VPN."],
            (Language::De, ActionId::ResetNetworkStack) => ["Winsock und TCP/IP sind die Grundlage der Netzwerkverbindungen in Windows", "Setzt Winsock und TCP/IP auf die Standardwerte zurück, um gestörte Verbindungen zu reparieren", "Der PC muss neu starten. Eine feste IP wird gelöscht und VPNs müssen eventuell neu installiert werden."],
            (Language::Ru, ActionId::ResetNetworkStack) => ["Winsock и TCP/IP лежат в основе сетевых подключений Windows", "Сбрасывает Winsock и TCP/IP к стандартным настройкам, чтобы исправить сбои подключения", "Нужна перезагрузка ПК. Статический IP удаляется, а VPN может потребоваться переустановить."],
            (Language::Zh, ActionId::ResetNetworkStack) => ["Winsock 和 TCP/IP 是 Windows 网络连接的基础", "将 Winsock 和 TCP/IP 重置为默认值，修复异常的连接", "需要重启电脑。固定 IP 会被清除，VPN 可能需要重新安装。"],
            (Language::PtBr, ActionId::SetDnsCloudflare) => ["DNS público da Cloudflare, nos endereços 1.1.1.1 e 1.0.0.1", dns_does, dns_cons],
            (Language::En, ActionId::SetDnsCloudflare) => ["Cloudflare public DNS, at 1.1.1.1 and 1.0.0.1", dns_does, dns_cons],
            (Language::Es, ActionId::SetDnsCloudflare) => ["DNS público de Cloudflare, en las direcciones 1.1.1.1 y 1.0.0.1", dns_does, dns_cons],
            (Language::De, ActionId::SetDnsCloudflare) => ["Öffentlicher DNS von Cloudflare unter 1.1.1.1 und 1.0.0.1", dns_does, dns_cons],
            (Language::Ru, ActionId::SetDnsCloudflare) => ["Публичный DNS Cloudflare по адресам 1.1.1.1 и 1.0.0.1", dns_does, dns_cons],
            (Language::Zh, ActionId::SetDnsCloudflare) => ["Cloudflare 公共 DNS，地址为 1.1.1.1 和 1.0.0.1", dns_does, dns_cons],
            (Language::PtBr, ActionId::SetDnsGoogle) => ["DNS público do Google, nos endereços 8.8.8.8 e 8.8.4.4", dns_does, dns_cons],
            (Language::En, ActionId::SetDnsGoogle) => ["Google Public DNS, at 8.8.8.8 and 8.8.4.4", dns_does, dns_cons],
            (Language::Es, ActionId::SetDnsGoogle) => ["DNS público de Google, en las direcciones 8.8.8.8 y 8.8.4.4", dns_does, dns_cons],
            (Language::De, ActionId::SetDnsGoogle) => ["Öffentlicher DNS von Google unter 8.8.8.8 und 8.8.4.4", dns_does, dns_cons],
            (Language::Ru, ActionId::SetDnsGoogle) => ["Публичный DNS Google по адресам 8.8.8.8 и 8.8.4.4", dns_does, dns_cons],
            (Language::Zh, ActionId::SetDnsGoogle) => ["Google 公共 DNS，地址为 8.8.8.8 和 8.8.4.4", dns_does, dns_cons],
            (Language::PtBr, ActionId::SetDnsQuad9) => ["DNS público do Quad9, no endereço 9.9.9.9, que bloqueia sites maliciosos conhecidos", dns_does, "Pode bloquear algum site legítimo por engano. Nomes internos da rede da empresa podem parar de funcionar."],
            (Language::En, ActionId::SetDnsQuad9) => ["Quad9 public DNS, at 9.9.9.9, which blocks known malicious sites", dns_does, "It may block a legitimate site by mistake. Internal company network names may stop working."],
            (Language::Es, ActionId::SetDnsQuad9) => ["DNS público de Quad9, en la dirección 9.9.9.9, que bloquea sitios maliciosos conocidos", dns_does, "Puede bloquear algún sitio legítimo por error. Los nombres internos de la red de empresa pueden dejar de funcionar."],
            (Language::De, ActionId::SetDnsQuad9) => ["Öffentlicher DNS von Quad9 unter 9.9.9.9, der bekannte schädliche Websites blockiert", dns_does, "Er kann versehentlich eine seriöse Website blockieren. Interne Namen im Firmennetz funktionieren eventuell nicht mehr."],
            (Language::Ru, ActionId::SetDnsQuad9) => ["Публичный DNS Quad9 по адресу 9.9.9.9, который блокирует известные вредоносные сайты", dns_does, "Может по ошибке заблокировать безопасный сайт. Внутренние имена корпоративной сети могут перестать работать."],
            (Language::Zh, ActionId::SetDnsQuad9) => ["Quad9 公共 DNS，地址为 9.9.9.9，会拦截已知的恶意网站", dns_does, "可能误拦正常网站。公司内网名称可能无法使用。"],
            (Language::PtBr, ActionId::SetDnsDhcp) => ["O DNS entregue automaticamente pelo roteador ou pelo provedor", "Apaga o DNS manual de todos os adaptadores ativos e volta ao automático", "A velocidade e a privacidade passam a depender do DNS do provedor"],
            (Language::En, ActionId::SetDnsDhcp) => ["The DNS your router or provider hands out automatically", "Clears the manual DNS on every active adapter and goes back to automatic", "Speed and privacy then depend on your provider's DNS"],
            (Language::Es, ActionId::SetDnsDhcp) => ["El DNS que el router o el proveedor asignan automáticamente", "Borra el DNS manual de todos los adaptadores activos y vuelve al automático", "La velocidad y la privacidad pasan a depender del DNS del proveedor"],
            (Language::De, ActionId::SetDnsDhcp) => ["Der DNS, den Router oder Anbieter automatisch zuweisen", "Entfernt den manuellen DNS von allen aktiven Adaptern und kehrt zu automatisch zurück", "Tempo und Datenschutz hängen dann vom DNS des Anbieters ab"],
            (Language::Ru, ActionId::SetDnsDhcp) => ["DNS, который автоматически выдаёт роутер или провайдер", "Удаляет ручной DNS на всех активных адаптерах и возвращает автоматический", "Скорость и конфиденциальность будут зависеть от DNS провайдера"],
            (Language::Zh, ActionId::SetDnsDhcp) => ["由路由器或运营商自动分配的 DNS", "清除所有活动适配器上手动设置的 DNS，恢复为自动", "速度和隐私将取决于运营商的 DNS"],
            (Language::PtBr, ActionId::RestoreDnsOriginal) => ["O DNS que estava configurado antes da primeira troca feita por este app", "Restaura os servidores DNS salvos de cada adaptador, em IPv4 e IPv6", "Nenhum"],
            (Language::En, ActionId::RestoreDnsOriginal) => ["The DNS that was set before this app first changed it", "Restores the saved DNS servers of each adapter, for IPv4 and IPv6", "None"],
            (Language::Es, ActionId::RestoreDnsOriginal) => ["El DNS que estaba configurado antes del primer cambio hecho por esta app", "Restaura los servidores DNS guardados de cada adaptador, en IPv4 e IPv6", "Ninguno"],
            (Language::De, ActionId::RestoreDnsOriginal) => ["Der DNS, der vor der ersten Änderung durch diese App eingestellt war", "Stellt die gespeicherten DNS-Server jedes Adapters für IPv4 und IPv6 wieder her", "Keine"],
            (Language::Ru, ActionId::RestoreDnsOriginal) => ["DNS, который был настроен до первого изменения этим приложением", "Восстанавливает сохранённые DNS-серверы каждого адаптера для IPv4 и IPv6", "Нет"],
            (Language::Zh, ActionId::RestoreDnsOriginal) => ["此应用首次更改前设置的 DNS", "恢复每个适配器已保存的 IPv4 和 IPv6 DNS 服务器", "没有"],
            (Language::PtBr, ActionId::RestartExplorer) => ["O Explorador de Arquivos controla a área de trabalho, a barra de tarefas e as pastas", "Fecha e abre de novo o Explorador para aplicar mudanças visuais sem reiniciar o PC", "As janelas de pastas abertas são fechadas e a barra de tarefas some por alguns segundos"],
            (Language::En, ActionId::RestartExplorer) => ["File Explorer runs the desktop, the taskbar and folder windows", "Closes and reopens File Explorer to apply visual changes without restarting the PC", "Open folder windows close and the taskbar disappears for a few seconds"],
            (Language::Es, ActionId::RestartExplorer) => ["El Explorador de archivos controla el escritorio, la barra de tareas y las carpetas", "Cierra y vuelve a abrir el Explorador para aplicar cambios visuales sin reiniciar el PC", "Las ventanas de carpetas abiertas se cierran y la barra de tareas desaparece unos segundos"],
            (Language::De, ActionId::RestartExplorer) => ["Der Explorer steuert Desktop, Taskleiste und Ordnerfenster", "Schließt den Explorer und öffnet ihn neu, um optische Änderungen ohne PC-Neustart zu übernehmen", "Geöffnete Ordnerfenster werden geschlossen und die Taskleiste verschwindet für ein paar Sekunden"],
            (Language::Ru, ActionId::RestartExplorer) => ["Проводник отвечает за рабочий стол, панель задач и окна папок", "Закрывает и снова открывает Проводник, чтобы применить изменения оформления без перезагрузки ПК", "Открытые окна папок закроются, а панель задач пропадёт на несколько секунд"],
            (Language::Zh, ActionId::RestartExplorer) => ["文件资源管理器负责桌面、任务栏和文件夹窗口", "关闭并重新打开文件资源管理器，无需重启电脑即可应用界面更改", "已打开的文件夹窗口会关闭，任务栏会消失几秒"],
        })
    }

    pub fn component_info(&self, id: ComponentId) -> [(&'static str, &'static str); 3] {
        let disk_only = match self.lang {
            Language::PtBr => "Nenhum além do espaço em disco",
            Language::En => "None beyond disk space",
            Language::Es => "Ninguno aparte del espacio en disco",
            Language::De => "Keine außer dem Speicherplatz",
            Language::Ru => "Нет, кроме места на диске",
            Language::Zh => "除了占用磁盘空间外没有其他影响",
        };
        self.info_sections(match (self.lang, id) {
            (Language::PtBr, ComponentId::VcModern) => ["Bibliotecas da Microsoft de que programas e jogos feitos em Visual C++ precisam para abrir", "Instala ou atualiza o Visual C++ 2015 a 2026 de 32 e 64 bits com o instalador oficial da Microsoft", disk_only],
            (Language::En, ComponentId::VcModern) => ["Microsoft libraries that programs and games built with Visual C++ need to run", "Installs or updates Visual C++ 2015 to 2026 for 32 and 64 bit with the official Microsoft installer", disk_only],
            (Language::Es, ComponentId::VcModern) => ["Bibliotecas de Microsoft que los programas y juegos hechos en Visual C++ necesitan para abrirse", "Instala o actualiza Visual C++ 2015 a 2026 de 32 y 64 bits con el instalador oficial de Microsoft", disk_only],
            (Language::De, ComponentId::VcModern) => ["Microsoft-Bibliotheken, die mit Visual C++ erstellte Programme und Spiele zum Starten brauchen", "Installiert oder aktualisiert Visual C++ 2015 bis 2026 für 32 und 64 Bit mit dem offiziellen Microsoft-Installer", disk_only],
            (Language::Ru, ComponentId::VcModern) => ["Библиотеки Microsoft, без которых не запускаются программы и игры на Visual C++", "Устанавливает или обновляет Visual C++ с 2015 по 2026 для 32 и 64 бит официальным установщиком Microsoft", disk_only],
            (Language::Zh, ComponentId::VcModern) => ["用 Visual C++ 开发的程序和游戏运行所需的 Microsoft 库", "使用 Microsoft 官方安装程序安装或更新 32 位和 64 位的 Visual C++ 2015 至 2026", disk_only],
            (Language::PtBr, ComponentId::VcLegacy) => ["Versões antigas do Visual C++, de 2005 a 2013, usadas por jogos e programas mais velhos", "Instala as versões que faltam, de 32 e 64 bits, com os instaladores oficiais da Microsoft", "Essas versões estão fora do suporte da Microsoft. Instale só se algum programa pedir."],
            (Language::En, ComponentId::VcLegacy) => ["Old Visual C++ versions, 2005 to 2013, used by older games and programs", "Installs the missing versions, 32 and 64 bit, with the official Microsoft installers", "These versions are out of Microsoft support. Install them only if a program asks for them."],
            (Language::Es, ComponentId::VcLegacy) => ["Versiones antiguas de Visual C++, de 2005 a 2013, que usan juegos y programas más viejos", "Instala las versiones que faltan, de 32 y 64 bits, con los instaladores oficiales de Microsoft", "Estas versiones están fuera del soporte de Microsoft. Instálalas solo si algún programa las pide."],
            (Language::De, ComponentId::VcLegacy) => ["Alte Visual C++-Versionen von 2005 bis 2013, die ältere Spiele und Programme nutzen", "Installiert die fehlenden Versionen für 32 und 64 Bit mit den offiziellen Microsoft-Installern", "Diese Versionen werden von Microsoft nicht mehr unterstützt. Installieren Sie sie nur, wenn ein Programm sie verlangt."],
            (Language::Ru, ComponentId::VcLegacy) => ["Старые версии Visual C++ с 2005 по 2013, которые нужны старым играм и программам", "Устанавливает недостающие версии для 32 и 64 бит официальными установщиками Microsoft", "Эти версии больше не поддерживаются Microsoft. Устанавливайте их, только если программа их требует."],
            (Language::Zh, ComponentId::VcLegacy) => ["旧版 Visual C++，从 2005 到 2013，供较老的游戏和程序使用", "使用 Microsoft 官方安装程序安装缺少的 32 位和 64 位版本", "这些版本已不受 Microsoft 支持。仅在程序需要时安装。"],
            (Language::PtBr, ComponentId::DirectX) => ["Arquivos antigos do DirectX 9, 10 e 11, como d3dx9 e XInput 1.3, que o Windows não traz", "Instala o DirectX End-User Runtime de junho de 2010 da Microsoft. O DirectX 12 não é alterado.", disk_only],
            (Language::En, ComponentId::DirectX) => ["Old DirectX 9, 10 and 11 files, such as d3dx9 and XInput 1.3, that Windows does not include", "Installs the Microsoft DirectX End-User Runtime from June 2010. DirectX 12 is not changed.", disk_only],
            (Language::Es, ComponentId::DirectX) => ["Archivos antiguos de DirectX 9, 10 y 11, como d3dx9 y XInput 1.3, que Windows no incluye", "Instala DirectX End-User Runtime de junio de 2010 de Microsoft. DirectX 12 no cambia.", disk_only],
            (Language::De, ComponentId::DirectX) => ["Alte Dateien von DirectX 9, 10 und 11 wie d3dx9 und XInput 1.3, die Windows nicht mitbringt", "Installiert die DirectX End-User Runtime von Microsoft vom Juni 2010. DirectX 12 bleibt unverändert.", disk_only],
            (Language::Ru, ComponentId::DirectX) => ["Старые файлы DirectX 9, 10 и 11, например d3dx9 и XInput 1.3, которых нет в Windows", "Устанавливает DirectX End-User Runtime от Microsoft за июнь 2010 года. DirectX 12 не меняется.", disk_only],
            (Language::Zh, ComponentId::DirectX) => ["Windows 未自带的 DirectX 9、10 和 11 旧文件，例如 d3dx9 和 XInput 1.3", "安装 Microsoft 2010 年 6 月版 DirectX End-User Runtime。DirectX 12 不受影响。", disk_only],
            (Language::PtBr, ComponentId::DotNet) => ["A base de que programas para Windows feitos em .NET precisam para abrir", "Atualiza as versões do .NET Desktop Runtime que você já tem. Se nenhuma tiver suporte, instala a versão LTS mais recente de 64 bits.", disk_only],
            (Language::En, ComponentId::DotNet) => ["The runtime that Windows programs built with .NET need to run", "Updates the .NET Desktop Runtime versions you already have. If none is supported, installs the latest 64 bit LTS version.", disk_only],
            (Language::Es, ComponentId::DotNet) => ["La base que los programas para Windows hechos en .NET necesitan para abrirse", "Actualiza las versiones de .NET Desktop Runtime que ya tienes. Si ninguna tiene soporte, instala la versión LTS más reciente de 64 bits.", disk_only],
            (Language::De, ComponentId::DotNet) => ["Die Laufzeit, die mit .NET erstellte Windows-Programme zum Starten brauchen", "Aktualisiert die vorhandenen Versionen der .NET Desktop Runtime. Ist keine unterstützte vorhanden, wird die neueste LTS-Version für 64 Bit installiert.", disk_only],
            (Language::Ru, ComponentId::DotNet) => ["Среда, без которой не запускаются программы для Windows на .NET", "Обновляет уже установленные версии .NET Desktop Runtime. Если поддерживаемых нет, ставит последнюю 64-битную версию LTS.", disk_only],
            (Language::Zh, ComponentId::DotNet) => ["用 .NET 开发的 Windows 程序运行所需的运行时", "更新已安装的 .NET Desktop Runtime 版本。如果没有受支持的版本，会安装最新的 64 位 LTS 版本。", disk_only],
            (Language::PtBr, ComponentId::Xna) => ["O XNA Framework 4.0 é usado por jogos independentes como Terraria", "Instala o XNA Framework 4.0 Redistributable oficial da Microsoft", "Está fora do suporte da Microsoft. Instale só se algum jogo pedir."],
            (Language::En, ComponentId::Xna) => ["XNA Framework 4.0 is used by indie games such as Terraria", "Installs the official Microsoft XNA Framework 4.0 Redistributable", "It is out of Microsoft support. Install it only if a game asks for it."],
            (Language::Es, ComponentId::Xna) => ["XNA Framework 4.0 lo usan juegos independientes como Terraria", "Instala el XNA Framework 4.0 Redistributable oficial de Microsoft", "Está fuera del soporte de Microsoft. Instálalo solo si algún juego lo pide."],
            (Language::De, ComponentId::Xna) => ["Das XNA Framework 4.0 wird von Indie-Spielen wie Terraria genutzt", "Installiert das offizielle XNA Framework 4.0 Redistributable von Microsoft", "Es wird von Microsoft nicht mehr unterstützt. Installieren Sie es nur, wenn ein Spiel es verlangt."],
            (Language::Ru, ComponentId::Xna) => ["XNA Framework 4.0 используют инди-игры, например Terraria", "Устанавливает официальный XNA Framework 4.0 Redistributable от Microsoft", "Microsoft его больше не поддерживает. Устанавливайте, только если игра его требует."],
            (Language::Zh, ComponentId::Xna) => ["XNA Framework 4.0 供 Terraria 等独立游戏使用", "安装 Microsoft 官方的 XNA Framework 4.0 Redistributable", "它已不受 Microsoft 支持。仅在游戏需要时安装。"],
            (Language::PtBr, ComponentId::OpenAl) => ["O OpenAL é uma biblioteca de áudio 3D usada por jogos antigos", "Instala o OpenAL pelo instalador oficial do site openal.org", disk_only],
            (Language::En, ComponentId::OpenAl) => ["OpenAL is a 3D audio library used by older games", "Installs OpenAL with the official installer from openal.org", disk_only],
            (Language::Es, ComponentId::OpenAl) => ["OpenAL es una biblioteca de audio 3D que usan juegos antiguos", "Instala OpenAL con el instalador oficial de openal.org", disk_only],
            (Language::De, ComponentId::OpenAl) => ["OpenAL ist eine 3D-Audiobibliothek, die ältere Spiele nutzen", "Installiert OpenAL mit dem offiziellen Installer von openal.org", disk_only],
            (Language::Ru, ComponentId::OpenAl) => ["Библиотека объёмного звука OpenAL, которую используют старые игры", "Устанавливает OpenAL официальным установщиком с сайта openal.org", disk_only],
            (Language::Zh, ComponentId::OpenAl) => ["OpenAL 是老游戏使用的 3D 音频库", "使用 openal.org 的官方安装程序安装 OpenAL", disk_only],
            (Language::PtBr, ComponentId::PhysX) => ["O NVIDIA PhysX calcula a física de alguns jogos, como explosões, tecidos e partículas", "Instala a versão mais recente do PhysX System Software direto da NVIDIA", disk_only],
            (Language::En, ComponentId::PhysX) => ["NVIDIA PhysX handles physics in some games, such as explosions, cloth and particles", "Installs the latest PhysX System Software straight from NVIDIA", disk_only],
            (Language::Es, ComponentId::PhysX) => ["NVIDIA PhysX calcula la física de algunos juegos, como explosiones, telas y partículas", "Instala la versión más reciente de PhysX System Software directamente de NVIDIA", disk_only],
            (Language::De, ComponentId::PhysX) => ["NVIDIA PhysX berechnet in manchen Spielen die Physik, etwa Explosionen, Stoffe und Partikel", "Installiert die neueste PhysX System Software direkt von NVIDIA", disk_only],
            (Language::Ru, ComponentId::PhysX) => ["NVIDIA PhysX рассчитывает физику в некоторых играх, например взрывы, ткани и частицы", "Устанавливает последнюю версию PhysX System Software напрямую с сайта NVIDIA", disk_only],
            (Language::Zh, ComponentId::PhysX) => ["NVIDIA PhysX 为部分游戏计算物理效果，例如爆炸、布料和粒子", "直接从 NVIDIA 安装最新的 PhysX System Software", disk_only],
        })
    }

    pub fn factory_all_users_info(&self) -> [(&'static str, &'static str); 3] {
        self.info_sections(match self.lang {
            Language::PtBr => ["Define se a remoção vale só para sua conta ou para todas as contas deste PC", "Ligado, desinstala os apps selecionados de todas as contas que já existem", "Outras pessoas que usam o PC também perdem esses apps"],
            Language::En => ["Sets whether removal applies only to your account or to every account on this PC", "When on, uninstalls the selected apps from every existing account", "Other people who use the PC lose these apps too"],
            Language::Es => ["Define si la eliminación se aplica solo a tu cuenta o a todas las cuentas de este PC", "Si está activado, desinstala las apps seleccionadas de todas las cuentas existentes", "Las demás personas que usan el PC también pierden esas apps"],
            Language::De => ["Legt fest, ob die Entfernung nur für Ihr Konto oder für alle Konten dieses PCs gilt", "Wenn aktiviert, werden die ausgewählten Apps aus allen vorhandenen Konten deinstalliert", "Auch andere Personen, die den PC nutzen, verlieren diese Apps"],
            Language::Ru => ["Определяет, удалять приложения только из вашей учётной записи или из всех учётных записей этого ПК", "Если включено, выбранные приложения удаляются из всех существующих учётных записей", "Другие пользователи этого ПК тоже лишатся этих приложений"],
            Language::Zh => ["设置移除只对你的账户生效，还是对这台电脑上的所有账户生效", "打开后，会从所有现有账户中卸载所选应用", "使用这台电脑的其他人也会失去这些应用"],
        })
    }

    pub fn factory_new_profiles_info(&self) -> [(&'static str, &'static str); 3] {
        self.info_sections(match self.lang {
            Language::PtBr => ["O Windows guarda uma cópia dos apps de fábrica para instalar em cada conta nova", "Ligado, apaga essa cópia para que os apps não voltem em contas novas", "Quem quiser o app numa conta nova vai precisar instalar pela Microsoft Store"],
            Language::En => ["Windows keeps a copy of preinstalled apps to install in every new account", "When on, deletes that copy so the apps do not come back in new accounts", "Anyone who wants the app in a new account has to install it from the Microsoft Store"],
            Language::Es => ["Windows guarda una copia de las apps preinstaladas para instalarlas en cada cuenta nueva", "Si está activado, borra esa copia para que las apps no vuelvan en cuentas nuevas", "Quien quiera la app en una cuenta nueva tendrá que instalarla desde Microsoft Store"],
            Language::De => ["Windows bewahrt eine Kopie der vorinstallierten Apps auf, um sie in jedem neuen Konto zu installieren", "Wenn aktiviert, wird diese Kopie gelöscht, damit die Apps in neuen Konten nicht zurückkommen", "Wer die App in einem neuen Konto möchte, muss sie aus dem Microsoft Store installieren"],
            Language::Ru => ["Windows хранит копию предустановленных приложений, чтобы ставить их в каждую новую учётную запись", "Если включено, эта копия удаляется, и приложения не появятся в новых учётных записях", "Чтобы получить приложение в новой учётной записи, его придётся установить из Microsoft Store"],
            Language::Zh => ["Windows 会保留预装应用的副本，用于安装到每个新账户", "打开后会删除该副本，新账户中不会再出现这些应用", "如果新账户需要该应用，必须从 Microsoft Store 安装"],
        })
    }

    pub fn driver_update_info(&self) -> [(&'static str, &'static str); 3] {
        self.info_sections(match self.lang {
            Language::PtBr => ["Busca drivers mais novos para os dispositivos deste PC", "Procura no Windows Update, no Catálogo do Microsoft Update e na NVIDIA. Antes de instalar, cria um ponto de restauração e guarda uma cópia do driver atual.", "Um driver novo pode causar problemas em algum dispositivo. Se acontecer, reverta o driver ou use o ponto de restauração."],
            Language::En => ["Looks for newer drivers for the devices in this PC", "Searches Windows Update, the Microsoft Update Catalog and NVIDIA. Before installing, it creates a restore point and keeps a copy of the current driver.", "A new driver can cause problems with a device. If that happens, roll back the driver or use the restore point."],
            Language::Es => ["Busca controladores más nuevos para los dispositivos de este PC", "Busca en Windows Update, el Catálogo de Microsoft Update y NVIDIA. Antes de instalar, crea un punto de restauración y guarda una copia del controlador actual.", "Un controlador nuevo puede causar problemas en algún dispositivo. Si pasa, revierte el controlador o usa el punto de restauración."],
            Language::De => ["Sucht neuere Treiber für die Geräte dieses PCs", "Durchsucht Windows Update, den Microsoft Update-Katalog und NVIDIA. Vor der Installation werden ein Wiederherstellungspunkt und eine Kopie des aktuellen Treibers angelegt.", "Ein neuer Treiber kann bei einem Gerät Probleme verursachen. Setzen Sie den Treiber dann zurück oder nutzen Sie den Wiederherstellungspunkt."],
            Language::Ru => ["Ищет более новые драйверы для устройств этого ПК", "Проверяет Центр обновления Windows, Каталог Центра обновления Майкрософт и NVIDIA. Перед установкой создаёт точку восстановления и сохраняет копию текущего драйвера.", "Новый драйвер может вызвать проблемы с устройством. В этом случае откатите драйвер или воспользуйтесь точкой восстановления."],
            Language::Zh => ["为这台电脑的设备查找更新的驱动程序", "搜索 Windows 更新、Microsoft 更新目录和 NVIDIA。安装前会创建还原点并保留当前驱动程序的副本。", "新驱动程序可能导致设备出现问题。出现问题时，请回退驱动程序或使用还原点。"],
        })
    }

    pub fn profile_info(&self) -> [(&'static str, &'static str); 3] {
        self.info_sections(match self.lang {
            Language::PtBr => ["Um arquivo com o estado das otimizações deste app, para usar em outro PC", "Exportar salva o que está ligado e desligado. Importar mostra o que vai mudar e só aplica depois da sua confirmação.", "Limpezas, DNS, drivers e apps removidos não vão no arquivo"],
            Language::En => ["A file with the state of this app's tweaks, to use on another PC", "Export saves what is on and off. Import shows what will change and only applies it after you confirm.", "Cleanups, DNS, drivers and removed apps are not included in the file"],
            Language::Es => ["Un archivo con el estado de los ajustes de esta app, para usarlo en otro PC", "Exportar guarda lo que está activado y desactivado. Importar muestra lo que va a cambiar y solo lo aplica cuando confirmas.", "Las limpiezas, el DNS, los controladores y las apps quitadas no se incluyen en el archivo"],
            Language::De => ["Eine Datei mit dem Zustand der Optimierungen dieser App, zur Nutzung auf einem anderen PC", "Exportieren speichert, was ein- und ausgeschaltet ist. Importieren zeigt die Änderungen und übernimmt sie erst nach Ihrer Bestätigung.", "Bereinigungen, DNS, Treiber und entfernte Apps sind nicht in der Datei enthalten"],
            Language::Ru => ["Файл с состоянием оптимизаций этого приложения для переноса на другой ПК", "Экспорт сохраняет, что включено и выключено. Импорт показывает изменения и применяет их только после вашего подтверждения.", "Очистка, DNS, драйверы и удалённые приложения в файл не входят"],
            Language::Zh => ["记录此应用各项优化状态的文件，可在其他电脑上使用", "导出会保存哪些已打开、哪些已关闭。导入会先显示将要更改的内容，确认后才应用。", "清理、DNS、驱动程序和已移除的应用不包含在文件中"],
        })
    }

    pub fn backups_info(&self) -> [(&'static str, &'static str); 3] {
        self.info_sections(match self.lang {
            Language::PtBr => ["Cópias do estado original que o app salva antes da primeira mudança de cada opção", "Restaurar tudo desfaz de uma vez todas as mudanças que têm backup, inclusive o DNS", "Todas as otimizações são desfeitas juntas. O Copilot removido não é reinstalado."],
            Language::En => ["Copies of the original state the app saves before it first changes each option", "Restore all undoes every change that has a backup at once, including DNS", "All tweaks are undone together. A removed Copilot is not reinstalled."],
            Language::Es => ["Copias del estado original que la app guarda antes del primer cambio de cada opción", "Restaurar todo deshace de una vez todos los cambios que tienen copia, incluido el DNS", "Todos los ajustes se deshacen juntos. Copilot no se reinstala si lo quitaste."],
            Language::De => ["Kopien des ursprünglichen Zustands, die die App vor der ersten Änderung jeder Option speichert", "Alles zurücksetzen macht alle gesicherten Änderungen auf einmal rückgängig, auch den DNS", "Alle Optimierungen werden gemeinsam rückgängig gemacht. Ein entfernter Copilot wird nicht neu installiert."],
            Language::Ru => ["Копии исходного состояния, которые приложение сохраняет перед первым изменением каждого параметра", "Кнопка «Вернуть всё» отменяет сразу все изменения, для которых есть резервная копия, включая DNS", "Все оптимизации отменяются вместе. Удалённый Copilot не переустанавливается."],
            Language::Zh => ["应用在首次更改每个选项前保存的原始状态副本", "“全部还原”会一次撤销所有有备份的更改，包括 DNS", "所有优化会一起撤销。已移除的 Copilot 不会重新安装。"],
        })
    }

    pub fn theme_info(&self) -> [(&'static str, &'static str); 3] {
        self.info_sections(match self.lang {
            Language::PtBr => ["As cores do app, claras ou escuras", "Sistema segue o tema do Windows. Escuro e Claro deixam as cores fixas.", "Nenhum. O tema do Windows não muda."],
            Language::En => ["The app's colors, light or dark", "System follows the Windows theme. Dark and Light keep the colors fixed.", "None. The Windows theme does not change."],
            Language::Es => ["Los colores de la app, claros u oscuros", "Sistema sigue el tema de Windows. Oscuro y Claro dejan los colores fijos.", "Ninguno. El tema de Windows no cambia."],
            Language::De => ["Die Farben der App, hell oder dunkel", "System folgt dem Windows-Design. Dunkel und Hell behalten die Farben fest bei.", "Keine. Das Windows-Design bleibt unverändert."],
            Language::Ru => ["Цвета приложения, светлые или тёмные", "Системная повторяет тему Windows. Тёмная и Светлая оставляют цвета неизменными.", "Нет. Тема Windows не меняется."],
            Language::Zh => ["应用的配色，浅色或深色", "跟随系统会沿用 Windows 主题。深色和浅色会固定配色。", "无。Windows 主题不会改变。"],
        })
    }

    pub fn language_info(&self) -> [(&'static str, &'static str); 3] {
        self.info_sections(match self.lang {
            Language::PtBr => ["O idioma dos textos do app", "Troca na hora todos os textos, avisos e explicações para o idioma escolhido", "O idioma do Windows não muda. Em chinês, o app carrega uma fonte extra e usa mais memória."],
            Language::En => ["The language of the app's text", "Switches all text, messages and explanations to the chosen language right away", "The Windows language does not change. In Chinese, the app loads an extra font and uses more memory."],
            Language::Es => ["El idioma de los textos de la app", "Cambia al momento todos los textos, avisos y explicaciones al idioma elegido", "El idioma de Windows no cambia. En chino, la app carga una fuente extra y usa más memoria."],
            Language::De => ["Die Sprache der Texte in der App", "Stellt alle Texte, Hinweise und Erklärungen sofort auf die gewählte Sprache um", "Die Windows-Sprache bleibt gleich. Auf Chinesisch lädt die App eine zusätzliche Schriftart und braucht mehr Arbeitsspeicher."],
            Language::Ru => ["Язык текста в приложении", "Сразу переводит все тексты, уведомления и пояснения на выбранный язык", "Язык Windows не меняется. Для китайского приложение загружает дополнительный шрифт и использует больше памяти."],
            Language::Zh => ["应用中文字所用的语言", "立即将所有文字、提示和说明切换为所选语言", "不会更改 Windows 的语言。使用中文时，应用会加载额外字体并占用更多内存。"],
        })
    }

    pub fn restore_all_confirm_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Restaurar tudo?",
            Language::En => "Restore everything?",
            Language::Es => "¿Restaurar todo?",
            Language::De => "Alles zurücksetzen?",
            Language::Ru => "Вернуть всё?",
            Language::Zh => "全部还原？",
        }
    }

    pub fn restore_all_confirm_body(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr => format!("Todas as mudanças com backup voltam ao estado original de uma vez, inclusive o DNS. O Copilot removido não é reinstalado.\n\nItens com backup: {}", count),
            Language::En => format!("Every change that has a backup goes back to its original state at once, including DNS. A removed Copilot is not reinstalled.\n\nItems with a backup: {}", count),
            Language::Es => format!("Todos los cambios con copia vuelven a su estado original de una vez, incluido el DNS. Copilot no se reinstala si lo quitaste.\n\nElementos con copia: {}", count),
            Language::De => format!("Alle gesicherten Änderungen werden auf einmal auf den ursprünglichen Zustand zurückgesetzt, auch der DNS. Ein entfernter Copilot wird nicht neu installiert.\n\nGesicherte Einträge: {}", count),
            Language::Ru => format!("Все изменения, для которых есть резервная копия, сразу вернутся к исходному состоянию, включая DNS. Удалённый Copilot не переустанавливается.\n\nПунктов с резервной копией: {}", count),
            Language::Zh => format!("所有有备份的更改会一次恢复到原始状态，包括 DNS。已移除的 Copilot 不会重新安装。\n\n有备份的项目：{}", count),
        }
    }

    pub fn action_confirm_text(&self, action: ActionId) -> (&'static str, &'static str) {
        match (self.lang, action) {
            (Language::PtBr, ActionId::EmptyRecycleBin) => ("Esvaziar a Lixeira?", "Tudo o que está na Lixeira de todas as unidades é apagado de vez. Não dá para recuperar os arquivos depois."),
            (Language::En, ActionId::EmptyRecycleBin) => ("Empty the Recycle Bin?", "Everything in the Recycle Bin on every drive is permanently deleted. The files cannot be recovered afterwards."),
            (Language::Es, ActionId::EmptyRecycleBin) => ("¿Vaciar la Papelera de reciclaje?", "Todo lo que hay en la Papelera de reciclaje de todas las unidades se borra para siempre. Después no se pueden recuperar los archivos."),
            (Language::De, ActionId::EmptyRecycleBin) => ("Papierkorb leeren?", "Alles im Papierkorb aller Laufwerke wird endgültig gelöscht. Die Dateien lassen sich danach nicht wiederherstellen."),
            (Language::Ru, ActionId::EmptyRecycleBin) => ("Очистить Корзину?", "Всё содержимое Корзины на всех дисках будет удалено безвозвратно. Восстановить файлы потом будет нельзя."),
            (Language::Zh, ActionId::EmptyRecycleBin) => ("清空回收站？", "所有驱动器回收站中的内容都会被永久删除。之后无法再恢复这些文件。"),
            (Language::PtBr, ActionId::ResetNetworkStack) => ("Reparar a conexão de rede?", "O Winsock e o TCP/IP voltam ao padrão. O IP fixo é apagado, VPNs podem precisar ser reinstaladas e o PC precisa reiniciar."),
            (Language::En, ActionId::ResetNetworkStack) => ("Repair the network connection?", "Winsock and TCP/IP go back to their defaults. A static IP is erased, VPNs may need to be reinstalled and the PC needs a restart."),
            (Language::Es, ActionId::ResetNetworkStack) => ("¿Reparar la conexión de red?", "Winsock y TCP/IP vuelven a sus valores predeterminados. La IP fija se borra, puede que tengas que reinstalar las VPN y hay que reiniciar el PC."),
            (Language::De, ActionId::ResetNetworkStack) => ("Netzwerkverbindung reparieren?", "Winsock und TCP/IP werden auf die Standardwerte zurückgesetzt. Eine feste IP wird gelöscht, VPNs müssen eventuell neu installiert werden und der PC muss neu starten."),
            (Language::Ru, ActionId::ResetNetworkStack) => ("Исправить сетевое подключение?", "Winsock и TCP/IP вернутся к стандартным настройкам. Статический IP удалится, VPN может потребоваться переустановить, а ПК нужно будет перезагрузить."),
            (Language::Zh, ActionId::ResetNetworkStack) => ("修复网络连接？", "Winsock 和 TCP/IP 将恢复为默认值。固定 IP 会被清除，VPN 可能需要重新安装，并且需要重启电脑。"),
            _ => (self.action_title(action), self.action_desc(action)),
        }
    }

    pub fn profile_error(&self, error: crate::config::ProfileError) -> &'static str {
        use crate::config::ProfileError;
        match (self.lang, error) {
            (Language::PtBr, ProfileError::Read) => "Não foi possível abrir o arquivo",
            (Language::PtBr, ProfileError::Write) => "Não foi possível salvar o arquivo",
            (Language::PtBr, ProfileError::Invalid) => "O arquivo não é um perfil válido do Overload",
            (Language::En, ProfileError::Read) => "Could not open the file",
            (Language::En, ProfileError::Write) => "Could not save the file",
            (Language::En, ProfileError::Invalid) => "This file is not a valid Overload profile",
            (Language::Es, ProfileError::Read) => "No se pudo abrir el archivo",
            (Language::Es, ProfileError::Write) => "No se pudo guardar el archivo",
            (Language::Es, ProfileError::Invalid) => "El archivo no es un perfil válido de Overload",
            (Language::De, ProfileError::Read) => "Die Datei konnte nicht geöffnet werden",
            (Language::De, ProfileError::Write) => "Die Datei konnte nicht gespeichert werden",
            (Language::De, ProfileError::Invalid) => "Die Datei ist kein gültiges Overload-Profil",
            (Language::Ru, ProfileError::Read) => "Не удалось открыть файл",
            (Language::Ru, ProfileError::Write) => "Не удалось сохранить файл",
            (Language::Ru, ProfileError::Invalid) => "Файл не является профилем Overload",
            (Language::Zh, ProfileError::Read) => "无法打开文件",
            (Language::Zh, ProfileError::Write) => "无法保存文件",
            (Language::Zh, ProfileError::Invalid) => "该文件不是有效的 Overload 配置",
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
