use crate::tweaks::{ActionId, Category, PresetKind, RiskLevel, TweakId};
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

    pub fn group_system(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "SISTEMA",
            Language::En => "SYSTEM",
            Language::Es => "SISTEMA",
            Language::De => "SYSTEM",
            Language::Ru => "СИСТЕМА",
            Language::Zh => "系统",
        }
    }

    pub fn group_tuning(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "OTIMIZAÇÃO",
            Language::En => "TUNING",
            Language::Es => "AJUSTES",
            Language::De => "OPTIMIERUNG",
            Language::Ru => "НАСТРОЙКА",
            Language::Zh => "优化",
        }
    }

    pub fn category_name(&self, cat: Category) -> &'static str {
        match (self.lang, cat) {
            (Language::PtBr, Category::Overview) => "Início",
            (Language::PtBr, Category::AiCopilot) => "IA e Copilot",
            (Language::PtBr, Category::WindowsUpdate) => "Windows Update",
            (Language::PtBr, Category::Privacy) => "Privacidade",
            (Language::PtBr, Category::DebloatUi) => "Limpeza de Apps e Visual",
            (Language::PtBr, Category::Performance) => "Desempenho",
            (Language::PtBr, Category::Maintenance) => "Limpeza e Disco",
            (Language::PtBr, Category::Network) => "Rede e DNS",

            (Language::En, Category::Overview) => "Home",
            (Language::En, Category::AiCopilot) => "AI & Copilot",
            (Language::En, Category::WindowsUpdate) => "Windows Update",
            (Language::En, Category::Privacy) => "Privacy",
            (Language::En, Category::DebloatUi) => "Debloat & UI",
            (Language::En, Category::Performance) => "Performance",
            (Language::En, Category::Maintenance) => "Cleanup",
            (Language::En, Category::Network) => "Network & DNS",

            (Language::Es, Category::Overview) => "Inicio",
            (Language::Es, Category::AiCopilot) => "IA y Copilot",
            (Language::Es, Category::WindowsUpdate) => "Windows Update",
            (Language::Es, Category::Privacy) => "Privacidad",
            (Language::Es, Category::DebloatUi) => "Limpieza y Menús",
            (Language::Es, Category::Performance) => "Rendimiento",
            (Language::Es, Category::Maintenance) => "Limpieza de Disco",
            (Language::Es, Category::Network) => "Red y DNS",

            (Language::De, Category::Overview) => "Start",
            (Language::De, Category::AiCopilot) => "KI & Copilot",
            (Language::De, Category::WindowsUpdate) => "Windows Update",
            (Language::De, Category::Privacy) => "Datenschutz",
            (Language::De, Category::DebloatUi) => "Apps & Oberfläche",
            (Language::De, Category::Performance) => "Leistung",
            (Language::De, Category::Maintenance) => "Bereinigung",
            (Language::De, Category::Network) => "Netzwerk & DNS",

            (Language::Ru, Category::Overview) => "Главная",
            (Language::Ru, Category::AiCopilot) => "ИИ и Copilot",
            (Language::Ru, Category::WindowsUpdate) => "Обновления",
            (Language::Ru, Category::Privacy) => "Приватность",
            (Language::Ru, Category::DebloatUi) => "Мусор и интерфейс",
            (Language::Ru, Category::Performance) => "Производительность",
            (Language::Ru, Category::Maintenance) => "Очистка диска",
            (Language::Ru, Category::Network) => "Сеть и DNS",

            (Language::Zh, Category::Overview) => "主页",
            (Language::Zh, Category::AiCopilot) => "AI 与 Copilot",
            (Language::Zh, Category::WindowsUpdate) => "系统更新",
            (Language::Zh, Category::Privacy) => "隐私保护",
            (Language::Zh, Category::DebloatUi) => "精简与界面",
            (Language::Zh, Category::Performance) => "性能调优",
            (Language::Zh, Category::Maintenance) => "磁盘清理",
            (Language::Zh, Category::Network) => "网络与 DNS",
        }
    }

    pub fn hero_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Deixe seu Windows mais leve",
            Language::En => "Make your Windows lighter",
            Language::Es => "Deja tu Windows más ligero",
            Language::De => "Mach dein Windows schlanker",
            Language::Ru => "Сделай Windows быстрее и чище",
            Language::Zh => "让你的 Windows 更轻更快",
        }
    }

    pub fn hero_subtitle(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Escolha um perfil pronto ou ajuste o que quiser. Tudo fica salvo em backup para desfazer depois.",
            Language::En => "Pick a quick preset or tweak things one by one. Everything is backed up so you can undo anytime.",
            Language::Es => "Elige un perfil rápido o ajusta lo que quieras. Todo guarda copia de seguridad para volver atrás.",
            Language::De => "Wähl ein fertiges Profil oder pass einzelne Punkte an. Alles wird vorher gesichert.",
            Language::Ru => "Выбери готовый профиль или настрой вручную. Перед изменениями всё сохраняется в бэкап.",
            Language::Zh => "选一个预设方案，或者按需单独开关。改动前都会自动备份，随时能还原。",
        }
    }

    pub fn preset_name(&self, preset: PresetKind) -> &'static str {
        match (self.lang, preset) {
            (Language::PtBr, PresetKind::EssentialSafe) => "Essencial Seguro",
            (Language::PtBr, PresetKind::LowEndPc) => "PC Fraco (Máxima Leveza)",
            (Language::PtBr, PresetKind::Gamer) => "Perfil Gamer",

            (Language::En, PresetKind::EssentialSafe) => "Safe Essentials",
            (Language::En, PresetKind::LowEndPc) => "Low-End PC",
            (Language::En, PresetKind::Gamer) => "Gaming",

            (Language::Es, PresetKind::EssentialSafe) => "Esencial Seguro",
            (Language::Es, PresetKind::LowEndPc) => "PC Básico",
            (Language::Es, PresetKind::Gamer) => "Modo Gamer",

            (Language::De, PresetKind::EssentialSafe) => "Sicher & Sauber",
            (Language::De, PresetKind::LowEndPc) => "Schwacher PC",
            (Language::De, PresetKind::Gamer) => "Gaming",

            (Language::Ru, PresetKind::EssentialSafe) => "Базовый безопасный",
            (Language::Ru, PresetKind::LowEndPc) => "Для слабого ПК",
            (Language::Ru, PresetKind::Gamer) => "Игровой",

            (Language::Zh, PresetKind::EssentialSafe) => "安全精简",
            (Language::Zh, PresetKind::LowEndPc) => "老电脑极简",
            (Language::Zh, PresetKind::Gamer) => "游戏性能",
        }
    }

    pub fn preset_desc(&self, preset: PresetKind) -> &'static str {
        match (self.lang, preset) {
            (Language::PtBr, PresetKind::EssentialSafe) => "Tira Copilot, anúncios, widgets e telemetria sem mexer no que é crítico.",
            (Language::PtBr, PresetKind::LowEndPc) => "Corta processos em segundo plano, hibernação, SysMain e pausa updates.",
            (Language::PtBr, PresetKind::Gamer) => "Ativa Desempenho Máximo, Modo Jogo e limpa peso morto em segundo plano.",

            (Language::En, PresetKind::EssentialSafe) => "Removes Copilot, ads, widgets and telemetry without breaking anything.",
            (Language::En, PresetKind::LowEndPc) => "Cuts background apps, hibernation, SysMain and pauses updates.",
            (Language::En, PresetKind::Gamer) => "Turns on Ultimate Performance, Game Mode and trims background clutter.",

            (Language::Es, PresetKind::EssentialSafe) => "Quita Copilot, anuncios, widgets y telemetría sin romper nada.",
            (Language::Es, PresetKind::LowEndPc) => "Corta apps en segundo plano, hibernación, SysMain y pausa updates.",
            (Language::Es, PresetKind::Gamer) => "Activa Máximo Rendimiento, Modo Juego y quita procesos molestos.",

            (Language::De, PresetKind::EssentialSafe) => "Entfernt Copilot, Werbung, Widgets und Telemetrie ohne Risiko.",
            (Language::De, PresetKind::LowEndPc) => "Stoppt Hintergrund-Apps, Ruhezustand, SysMain und pausiert Updates.",
            (Language::De, PresetKind::Gamer) => "Aktiviert Ultimative Leistung, Spielmodus und spart Ressourcen.",

            (Language::Ru, PresetKind::EssentialSafe) => "Убирает Copilot, рекламу, виджеты и телеметрию без риска для системы.",
            (Language::Ru, PresetKind::LowEndPc) => "Отключает фоновые приложения, гибернацию, SysMain и автообновления.",
            (Language::Ru, PresetKind::Gamer) => "Включает макс. производительность, игровой режим и убирает лишнее из фона.",

            (Language::Zh, PresetKind::EssentialSafe) => "移除 Copilot、广告、小组件和遥测，不影响日常功能。",
            (Language::Zh, PresetKind::LowEndPc) => "关闭后台应用、休眠和 SysMain，并暂停自动更新，省内存省硬盘。",
            (Language::Zh, PresetKind::Gamer) => "开启卓越性能和游戏模式，减少后台抢资源。",
        }
    }

    pub fn tweak_title(&self, id: TweakId) -> &'static str {
        match (self.lang, id) {
            (Language::PtBr, TweakId::RemoveCopilot) => "Remover Microsoft Copilot",
            (Language::PtBr, TweakId::DisableRecall) => "Desativar Windows Recall",
            (Language::PtBr, TweakId::DisableClickToDo) => "Desativar Click to Do (IA)",
            (Language::PtBr, TweakId::DisableEdgeCopilot) => "Tirar Copilot do Edge",
            (Language::PtBr, TweakId::UpdatesSafePause) => "Pausar Updates Automáticos (Seguro)",
            (Language::PtBr, TweakId::UpdatesFullBlock) => "Bloquear Windows Update por Completo",
            (Language::PtBr, TweakId::DisableTelemetry) => "Desativar Telemetria do Windows",
            (Language::PtBr, TweakId::DisableAdvertisingId) => "Desativar ID de Anúncios",
            (Language::PtBr, TweakId::DisableActivityHistory) => "Desativar Histórico de Atividades",
            (Language::PtBr, TweakId::DisableFeedback) => "Silenciar Pedidos de Feedback",
            (Language::PtBr, TweakId::DisableTelemetryTasks) => "Desativar Tarefas de Coleta Agendadas",
            (Language::PtBr, TweakId::DisableWidgets) => "Desativar Widgets e Notícias",
            (Language::PtBr, TweakId::DisableStartBingSearch) => "Tirar Busca do Bing no Menu Iniciar",
            (Language::PtBr, TweakId::ClassicContextMenu) => "Menu de Botão Direito Clássico",
            (Language::PtBr, TweakId::DisableAdsAndSuggestions) => "Remover Sugestões e Anúncios do Sistema",
            (Language::PtBr, TweakId::DisableEdgeBackground) => "Parar Edge em Segundo Plano",
            (Language::PtBr, TweakId::RemoveOneDrive) => "Remover Microsoft OneDrive",
            (Language::PtBr, TweakId::UltimatePerformancePlan) => "Plano de Energia Desempenho Máximo",
            (Language::PtBr, TweakId::EnableGameMode) => "Modo de Jogo do Windows",
            (Language::PtBr, TweakId::DisableHibernation) => "Desativar Hibernação (Libera Espaço)",
            (Language::PtBr, TweakId::DisableFastStartup) => "Desativar Inicialização Rápida",
            (Language::PtBr, TweakId::DisableBackgroundApps) => "Bloquear Apps da Loja em Segundo Plano",
            (Language::PtBr, TweakId::DisableSysMain) => "Desativar SysMain (Superfetch)",
            (Language::PtBr, TweakId::DisableDeliveryOptP2p) => "Desativar P2P de Atualizações",

            (Language::En, TweakId::RemoveCopilot) => "Remove Microsoft Copilot",
            (Language::En, TweakId::DisableRecall) => "Disable Windows Recall",
            (Language::En, TweakId::DisableClickToDo) => "Disable Click to Do (AI)",
            (Language::En, TweakId::DisableEdgeCopilot) => "Remove Copilot from Edge",
            (Language::En, TweakId::UpdatesSafePause) => "Pause Auto Updates (Safe)",
            (Language::En, TweakId::UpdatesFullBlock) => "Completely Disable Windows Update",
            (Language::En, TweakId::DisableTelemetry) => "Disable Windows Telemetry",
            (Language::En, TweakId::DisableAdvertisingId) => "Disable Advertising ID",
            (Language::En, TweakId::DisableActivityHistory) => "Disable Activity History",
            (Language::En, TweakId::DisableFeedback) => "Turn Off Feedback Popups",
            (Language::En, TweakId::DisableTelemetryTasks) => "Disable Telemetry Scheduled Tasks",
            (Language::En, TweakId::DisableWidgets) => "Disable Widgets & News Feed",
            (Language::En, TweakId::DisableStartBingSearch) => "Remove Bing Web Search from Start",
            (Language::En, TweakId::ClassicContextMenu) => "Classic Right-Click Menu",
            (Language::En, TweakId::DisableAdsAndSuggestions) => "Remove Tips, Ads & Suggestions",
            (Language::En, TweakId::DisableEdgeBackground) => "Stop Edge Background Boost",
            (Language::En, TweakId::RemoveOneDrive) => "Remove Microsoft OneDrive",
            (Language::En, TweakId::UltimatePerformancePlan) => "Ultimate Performance Power Plan",
            (Language::En, TweakId::EnableGameMode) => "Windows Game Mode",
            (Language::En, TweakId::DisableHibernation) => "Disable Hibernation (Free Disk Space)",
            (Language::En, TweakId::DisableFastStartup) => "Disable Fast Startup",
            (Language::En, TweakId::DisableBackgroundApps) => "Block Store Apps in Background",
            (Language::En, TweakId::DisableSysMain) => "Disable SysMain (Superfetch)",
            (Language::En, TweakId::DisableDeliveryOptP2p) => "Disable P2P Update Sharing",

            (Language::Es, TweakId::RemoveCopilot) => "Quitar Microsoft Copilot",
            (Language::Es, TweakId::DisableRecall) => "Desactivar Windows Recall",
            (Language::Es, TweakId::DisableClickToDo) => "Desactivar Click to Do (IA)",
            (Language::Es, TweakId::DisableEdgeCopilot) => "Quitar Copilot de Edge",
            (Language::Es, TweakId::UpdatesSafePause) => "Pausar Updates Automáticos (Seguro)",
            (Language::Es, TweakId::UpdatesFullBlock) => "Bloquear Windows Update por Completo",
            (Language::Es, TweakId::DisableTelemetry) => "Desactivar Telemetría",
            (Language::Es, TweakId::DisableAdvertisingId) => "Desactivar ID de Publicidad",
            (Language::Es, TweakId::DisableActivityHistory) => "Desactivar Historial de Actividad",
            (Language::Es, TweakId::DisableFeedback) => "Silenciar Avisos de Comentarios",
            (Language::Es, TweakId::DisableTelemetryTasks) => "Desactivar Tareas de Telemetría",
            (Language::Es, TweakId::DisableWidgets) => "Quitar Widgets y Noticias",
            (Language::Es, TweakId::DisableStartBingSearch) => "Quitar Bing del Menú Inicio",
            (Language::Es, TweakId::ClassicContextMenu) => "Menú Clic Derecho Clásico",
            (Language::Es, TweakId::DisableAdsAndSuggestions) => "Quitar Anuncios y Sugerencias",
            (Language::Es, TweakId::DisableEdgeBackground) => "Evitar Edge en Segundo Plano",
            (Language::Es, TweakId::RemoveOneDrive) => "Quitar Microsoft OneDrive",
            (Language::Es, TweakId::UltimatePerformancePlan) => "Plan de Energía Máximo Rendimiento",
            (Language::Es, TweakId::EnableGameMode) => "Modo Juego de Windows",
            (Language::Es, TweakId::DisableHibernation) => "Desactivar Hibernación",
            (Language::Es, TweakId::DisableFastStartup) => "Desactivar Inicio Rápido",
            (Language::Es, TweakId::DisableBackgroundApps) => "Bloquear Apps en Segundo Plano",
            (Language::Es, TweakId::DisableSysMain) => "Desactivar SysMain (Superfetch)",
            (Language::Es, TweakId::DisableDeliveryOptP2p) => "Desactivar P2P de Actualizaciones",

            (Language::De, TweakId::RemoveCopilot) => "Microsoft Copilot entfernen",
            (Language::De, TweakId::DisableRecall) => "Windows Recall abschalten",
            (Language::De, TweakId::DisableClickToDo) => "Click to Do (KI) abschalten",
            (Language::De, TweakId::DisableEdgeCopilot) => "Copilot in Edge ausblenden",
            (Language::De, TweakId::UpdatesSafePause) => "Auto-Updates sicher pausieren",
            (Language::De, TweakId::UpdatesFullBlock) => "Windows Update komplett blockieren",
            (Language::De, TweakId::DisableTelemetry) => "Windows-Telemetrie stoppen",
            (Language::De, TweakId::DisableAdvertisingId) => "Werbe-ID deaktivieren",
            (Language::De, TweakId::DisableActivityHistory) => "Aktivitätsverlauf aus",
            (Language::De, TweakId::DisableFeedback) => "Feedback-Anfragen aus",
            (Language::De, TweakId::DisableTelemetryTasks) => "Telemetrie-Aufgaben deaktivieren",
            (Language::De, TweakId::DisableWidgets) => "Widgets & News deaktivieren",
            (Language::De, TweakId::DisableStartBingSearch) => "Bing-Suche im Startmenü aus",
            (Language::De, TweakId::ClassicContextMenu) => "Klassisches Rechtsklick-Menü",
            (Language::De, TweakId::DisableAdsAndSuggestions) => "Tipps & Werbung im System aus",
            (Language::De, TweakId::DisableEdgeBackground) => "Edge-Hintergrundstart stoppen",
            (Language::De, TweakId::RemoveOneDrive) => "Microsoft OneDrive entfernen",
            (Language::De, TweakId::UltimatePerformancePlan) => "Energiesparplan Ultimative Leistung",
            (Language::De, TweakId::EnableGameMode) => "Windows Spielmodus",
            (Language::De, TweakId::DisableHibernation) => "Ruhezustand aus (Speicher frei)",
            (Language::De, TweakId::DisableFastStartup) => "Schnellstart deaktivieren",
            (Language::De, TweakId::DisableBackgroundApps) => "Store-Apps im Hintergrund sperren",
            (Language::De, TweakId::DisableSysMain) => "SysMain (Superfetch) abschalten",
            (Language::De, TweakId::DisableDeliveryOptP2p) => "Update-P2P-Verteilung stoppen",

            (Language::Ru, TweakId::RemoveCopilot) => "Удалить Microsoft Copilot",
            (Language::Ru, TweakId::DisableRecall) => "Отключить Windows Recall",
            (Language::Ru, TweakId::DisableClickToDo) => "Отключить Click to Do (ИИ)",
            (Language::Ru, TweakId::DisableEdgeCopilot) => "Убрать Copilot из Edge",
            (Language::Ru, TweakId::UpdatesSafePause) => "Поставить обновления на паузу",
            (Language::Ru, TweakId::UpdatesFullBlock) => "Полностью отключить Windows Update",
            (Language::Ru, TweakId::DisableTelemetry) => "Отключить телеметрию",
            (Language::Ru, TweakId::DisableAdvertisingId) => "Отключить рекламный ID",
            (Language::Ru, TweakId::DisableActivityHistory) => "Отключить журнал действий",
            (Language::Ru, TweakId::DisableFeedback) => "Убрать запросы отзывов",
            (Language::Ru, TweakId::DisableTelemetryTasks) => "Отключить задачи сбора данных",
            (Language::Ru, TweakId::DisableWidgets) => "Убрать виджеты и новости",
            (Language::Ru, TweakId::DisableStartBingSearch) => "Убрать поиск Bing из Пуска",
            (Language::Ru, TweakId::ClassicContextMenu) => "Классическое меню правой кнопки",
            (Language::Ru, TweakId::DisableAdsAndSuggestions) => "Убрать рекламу и советы системы",
            (Language::Ru, TweakId::DisableEdgeBackground) => "Запретить Edge работать в фоне",
            (Language::Ru, TweakId::RemoveOneDrive) => "Удалить Microsoft OneDrive",
            (Language::Ru, TweakId::UltimatePerformancePlan) => "Схема: Макс. производительность",
            (Language::Ru, TweakId::EnableGameMode) => "Игровой режим Windows",
            (Language::Ru, TweakId::DisableHibernation) => "Отключить гибернацию (место на диске)",
            (Language::Ru, TweakId::DisableFastStartup) => "Отключить быстрый запуск",
            (Language::Ru, TweakId::DisableBackgroundApps) => "Запретить фоновые UWP-приложения",
            (Language::Ru, TweakId::DisableSysMain) => "Отключить SysMain (Superfetch)",
            (Language::Ru, TweakId::DisableDeliveryOptP2p) => "Отключить P2P-раздачу обновлений",

            (Language::Zh, TweakId::RemoveCopilot) => "彻底移除 Copilot",
            (Language::Zh, TweakId::DisableRecall) => "关闭 Windows Recall 回顾",
            (Language::Zh, TweakId::DisableClickToDo) => "关闭 Click to Do (AI)",
            (Language::Zh, TweakId::DisableEdgeCopilot) => "隐藏 Edge 侧栏 Copilot",
            (Language::Zh, TweakId::UpdatesSafePause) => "安全暂停自动更新",
            (Language::Zh, TweakId::UpdatesFullBlock) => "彻底禁用 Windows 更新",
            (Language::Zh, TweakId::DisableTelemetry) => "关闭系统遥测",
            (Language::Zh, TweakId::DisableAdvertisingId) => "关闭广告 ID",
            (Language::Zh, TweakId::DisableActivityHistory) => "关闭活动历史记录",
            (Language::Zh, TweakId::DisableFeedback) => "关闭系统反馈弹窗",
            (Language::Zh, TweakId::DisableTelemetryTasks) => "禁用遥测计划任务",
            (Language::Zh, TweakId::DisableWidgets) => "关闭小组件与新闻资讯",
            (Language::Zh, TweakId::DisableStartBingSearch) => "关闭开始菜单 Bing 网页搜索",
            (Language::Zh, TweakId::ClassicContextMenu) => "恢复经典右键菜单",
            (Language::Zh, TweakId::DisableAdsAndSuggestions) => "去除系统推荐与广告",
            (Language::Zh, TweakId::DisableEdgeBackground) => "禁止 Edge 后台常驻与自启",
            (Language::Zh, TweakId::RemoveOneDrive) => "彻底卸载 Microsoft OneDrive",
            (Language::Zh, TweakId::UltimatePerformancePlan) => "启用卓越性能电源计划",
            (Language::Zh, TweakId::EnableGameMode) => "Windows 游戏模式",
            (Language::Zh, TweakId::DisableHibernation) => "关闭休眠（释放 C 盘空间）",
            (Language::Zh, TweakId::DisableFastStartup) => "关闭快速启动",
            (Language::Zh, TweakId::DisableBackgroundApps) => "禁止商店应用后台运行",
            (Language::Zh, TweakId::DisableSysMain) => "关闭 SysMain (Superfetch)",
            (Language::Zh, TweakId::DisableDeliveryOptP2p) => "关闭更新 P2P 上传共享",
        }
    }

    pub fn tweak_desc(&self, id: TweakId) -> &'static str {
        match (self.lang, id) {
            (Language::PtBr, TweakId::RemoveCopilot) => "Desinstala o app Copilot e aplica a política oficial para não voltar.",
            (Language::PtBr, TweakId::DisableRecall) => "Impede o Windows de tirar prints contínuos da tela com IA (Win11).",
            (Language::PtBr, TweakId::DisableClickToDo) => "Desliga a camada de ações IA sobre a tela no Windows 11.",
            (Language::PtBr, TweakId::DisableEdgeCopilot) => "Esconde o botão e a barra lateral do Copilot dentro do Edge.",
            (Language::PtBr, TweakId::UpdatesSafePause) => "Bloqueia download automático por política; você ainda pode atualizar manualmente.",
            (Language::PtBr, TweakId::UpdatesFullBlock) => "Desativa wuauserv, UsoSvc, WaaSMedicSvc e tarefas. Guarda backup SDDL para reverter.",
            (Language::PtBr, TweakId::DisableTelemetry) => "Para o serviço DiagTrack e reduz envio de diagnóstico. Home/Pro mantêm nível mínimo 1.",
            (Language::PtBr, TweakId::DisableAdvertisingId) => "Evita rastreamento de anúncios entre aplicativos instalados.",
            (Language::PtBr, TweakId::DisableActivityHistory) => "Para de registrar e enviar seu histórico de uso para a conta Microsoft.",
            (Language::PtBr, TweakId::DisableFeedback) => "Acaba com aquelas janelas do Windows perguntando sua nota.",
            (Language::PtBr, TweakId::DisableTelemetryTasks) => "Desliga tarefas em segundo plano de diagnóstico e compatibilidade.",
            (Language::PtBr, TweakId::DisableWidgets) => "Remove o painel de widgets e feed de notícias da barra de tarefas.",
            (Language::PtBr, TweakId::DisableStartBingSearch) => "Busca no Iniciar fica só local e muito mais rápida, sem resultados da web.",
            (Language::PtBr, TweakId::ClassicContextMenu) => "Mostra todas as opções direto no clique direito sem precisar clicar em Mostrar mais.",
            (Language::PtBr, TweakId::DisableAdsAndSuggestions) => "Tira apps sugeridos, dicas na tela de bloqueio e banners no Explorer.",
            (Language::PtBr, TweakId::DisableEdgeBackground) => "Impede o Edge de pré-carregar no boot e consumir RAM fechado.",
            (Language::PtBr, TweakId::RemoveOneDrive) => "Desinstala o OneDrive, bloqueia o sync e tira da barra lateral sem apagar seus arquivos locais.",
            (Language::PtBr, TweakId::UltimatePerformancePlan) => "Reduz economia agressiva de CPU. Ótimo em desktop; em notebook gasta mais bateria.",
            (Language::PtBr, TweakId::EnableGameMode) => "Prioriza o jogo aberto e reduz interrupções de fundo. Recomendado deixar ligado.",
            (Language::PtBr, TweakId::DisableHibernation) => "Remove o arquivo hiberfil.sys e libera vários GB no disco C.",
            (Language::PtBr, TweakId::DisableFastStartup) => "Força desligamento limpo de verdade, evitando bugs de driver e dual-boot.",
            (Language::PtBr, TweakId::DisableBackgroundApps) => "Corta apps UWP rodando escondidos. Pode pausar notificações desses apps.",
            (Language::PtBr, TweakId::DisableSysMain) => "Ajuda em PC com HD mecânico e pouca RAM. Em SSD o ganho costuma ser mínimo.",
            (Language::PtBr, TweakId::DisableDeliveryOptP2p) => "Impede seu PC de usar upload da sua internet para enviar updates a outros PCs.",

            (Language::En, TweakId::RemoveCopilot) => "Uninstalls the Copilot app and sets official policies to keep it away.",
            (Language::En, TweakId::DisableRecall) => "Stops Windows from taking continuous AI screen snapshots (Win11).",
            (Language::En, TweakId::DisableClickToDo) => "Turns off the Click to Do AI screen overlay on Windows 11.",
            (Language::En, TweakId::DisableEdgeCopilot) => "Hides the Copilot sidebar and button inside Microsoft Edge.",
            (Language::En, TweakId::UpdatesSafePause) => "Stops automatic updates via policy while still letting you update manually.",
            (Language::En, TweakId::UpdatesFullBlock) => "Disables wuauserv, UsoSvc, WaaSMedicSvc and tasks. Saves SDDL backup to revert.",
            (Language::En, TweakId::DisableTelemetry) => "Stops DiagTrack and trims diagnostic uploads. Home/Pro enforce level 1 minimum.",
            (Language::En, TweakId::DisableAdvertisingId) => "Stops cross-app ad tracking using your Windows advertising ID.",
            (Language::En, TweakId::DisableActivityHistory) => "Stops logging and syncing your activity timeline to Microsoft.",
            (Language::En, TweakId::DisableFeedback) => "Stops Windows from popping up feedback requests.",
            (Language::En, TweakId::DisableTelemetryTasks) => "Disables scheduled compatibility and telemetry background tasks.",
            (Language::En, TweakId::DisableWidgets) => "Turns off the taskbar Widgets panel and news feed.",
            (Language::En, TweakId::DisableStartBingSearch) => "Makes Start search strictly local and snappier without Bing web clutter.",
            (Language::En, TweakId::ClassicContextMenu) => "Shows the full right-click menu right away without clicking Show more options.",
            (Language::En, TweakId::DisableAdsAndSuggestions) => "Removes suggested apps, lock screen tips and Explorer OneDrive banners.",
            (Language::En, TweakId::DisableEdgeBackground) => "Stops Edge from preloading at startup or staying alive when closed.",
            (Language::En, TweakId::RemoveOneDrive) => "Uninstalls OneDrive, blocks sync policy and hides the sidebar entry without deleting local files.",
            (Language::En, TweakId::UltimatePerformancePlan) => "Cuts aggressive CPU power saving. Best on desktops; uses more battery on laptops.",
            (Language::En, TweakId::EnableGameMode) => "Prioritizes games and reduces background noise. Recommended to keep on.",
            (Language::En, TweakId::DisableHibernation) => "Deletes hiberfil.sys and frees several GB on your system drive.",
            (Language::En, TweakId::DisableFastStartup) => "Forces a true clean shutdown, avoiding driver glitches and dual-boot issues.",
            (Language::En, TweakId::DisableBackgroundApps) => "Stops UWP apps from running silently. May pause notifications from those apps.",
            (Language::En, TweakId::DisableSysMain) => "Helps on HDDs with low RAM. On modern SSDs the impact is usually minimal.",
            (Language::En, TweakId::DisableDeliveryOptP2p) => "Stops Windows from using your upload bandwidth to share updates P2P.",

            (Language::Es, TweakId::RemoveCopilot) => "Desinstala Copilot y aplica políticas para que no vuelva.",
            (Language::Es, TweakId::DisableRecall) => "Evita que Windows capture tu pantalla con IA todo el tiempo (Win11).",
            (Language::Es, TweakId::DisableClickToDo) => "Apaga la capa de acciones IA en pantalla de Windows 11.",
            (Language::Es, TweakId::DisableEdgeCopilot) => "Oculta la barra lateral de Copilot dentro de Edge.",
            (Language::Es, TweakId::UpdatesSafePause) => "Frena descargas automáticas por política; puedes actualizar cuando quieras.",
            (Language::Es, TweakId::UpdatesFullBlock) => "Desactiva wuauserv, UsoSvc, WaaSMedicSvc y tareas. Guarda copia SDDL.",
            (Language::Es, TweakId::DisableTelemetry) => "Detiene DiagTrack y reduce diagnósticos. Home/Pro mantienen nivel mínimo 1.",
            (Language::Es, TweakId::DisableAdvertisingId) => "Evita el rastreo publicitario entre aplicaciones.",
            (Language::Es, TweakId::DisableActivityHistory) => "Deja de guardar y subir tu historial de actividad a Microsoft.",
            (Language::Es, TweakId::DisableFeedback) => "Quita las ventanas pidiendo opinión sobre Windows.",
            (Language::Es, TweakId::DisableTelemetryTasks) => "Desactiva tareas programadas de telemetría en segundo plano.",
            (Language::Es, TweakId::DisableWidgets) => "Quita el panel de widgets y noticias de la barra de tareas.",
            (Language::Es, TweakId::DisableStartBingSearch) => "La búsqueda en Inicio queda solo local y mucho más rápida.",
            (Language::Es, TweakId::ClassicContextMenu) => "Muestra el menú completo al hacer clic derecho sin pasos extra.",
            (Language::Es, TweakId::DisableAdsAndSuggestions) => "Quita sugerencias, apps promocionadas y avisos del Explorador.",
            (Language::Es, TweakId::DisableEdgeBackground) => "Evita que Edge arranque oculto y gaste RAM cerrado.",
            (Language::Es, TweakId::RemoveOneDrive) => "Desinstala OneDrive, bloquea la sincronización y lo quita del Explorador sin borrar tus archivos.",
            (Language::Es, TweakId::UltimatePerformancePlan) => "Ideal en PC de escritorio; en portátil consume más batería.",
            (Language::Es, TweakId::EnableGameMode) => "Prioriza juegos abiertos. Conviene dejarlo activado.",
            (Language::Es, TweakId::DisableHibernation) => "Borra hiberfil.sys y libera varios GB en el disco C.",
            (Language::Es, TweakId::DisableFastStartup) => "Apagado limpio real; evita fallos de drivers y arranque dual.",
            (Language::Es, TweakId::DisableBackgroundApps) => "Frena apps de la Tienda en segundo plano. Puede pausar sus avisos.",
            (Language::Es, TweakId::DisableSysMain) => "Útil en discos HDD con poca RAM; en SSD casi no cambia nada.",
            (Language::Es, TweakId::DisableDeliveryOptP2p) => "Evita que Windows use tu subida para repartir actualizaciones.",

            (Language::De, TweakId::RemoveCopilot) => "Deinstalliert Copilot und blockiert Neuinstallation per Richtlinie.",
            (Language::De, TweakId::DisableRecall) => "Verhindert laufende KI-Screenshots im Hintergrund (Win11).",
            (Language::De, TweakId::DisableClickToDo) => "Schaltet das Click-to-Do-KI-Overlay unter Windows 11 aus.",
            (Language::De, TweakId::DisableEdgeCopilot) => "Blendet die Copilot-Seitenleiste in Microsoft Edge aus.",
            (Language::De, TweakId::UpdatesSafePause) => "Stoppt Auto-Updates per Richtlinie; manuelle Suche bleibt möglich.",
            (Language::De, TweakId::UpdatesFullBlock) => "Deaktiviert wuauserv, UsoSvc, WaaSMedicSvc und Aufgaben inkl. SDDL-Backup.",
            (Language::De, TweakId::DisableTelemetry) => "Stoppt DiagTrack. Home/Pro erzwingen mindestens Stufe 1.",
            (Language::De, TweakId::DisableAdvertisingId) => "Verhindert App-übergreifendes Werbe-Tracking.",
            (Language::De, TweakId::DisableActivityHistory) => "Speichert und synchronisiert keinen Aktivitätsverlauf mehr.",
            (Language::De, TweakId::DisableFeedback) => "Keine Windows-Feedback-Popups mehr.",
            (Language::De, TweakId::DisableTelemetryTasks) => "Deaktiviert geplante Diagnose- und Telemetrie-Aufgaben.",
            (Language::De, TweakId::DisableWidgets) => "Entfernt Widgets und News aus der Taskleiste.",
            (Language::De, TweakId::DisableStartBingSearch) => "Startmenü-Suche bleibt rein lokal und deutlich schneller.",
            (Language::De, TweakId::ClassicContextMenu) => "Zeigt sofort das volle Rechtsklick-Menü ohne Extraklick.",
            (Language::De, TweakId::DisableAdsAndSuggestions) => "Entfernt App-Tipps, Sperrbildschirm-Hinweise und Explorer-Banner.",
            (Language::De, TweakId::DisableEdgeBackground) => "Edge startet nicht mehr heimlich im Hintergrund mit.",
            (Language::De, TweakId::RemoveOneDrive) => "Deinstalliert OneDrive, sperrt Sync und entfernt den Explorer-Eintrag. Lokale Dateien bleiben erhalten.",
            (Language::De, TweakId::UltimatePerformancePlan) => "Volle CPU-Bereitschaft. Super am Desktop, braucht mehr Akku am Laptop.",
            (Language::De, TweakId::EnableGameMode) => "Priorisiert Spiele im Vollbild. Sollte an bleiben.",
            (Language::De, TweakId::DisableHibernation) => "Löscht hiberfil.sys und gibt mehrere GB auf Laufwerk C frei.",
            (Language::De, TweakId::DisableFastStartup) => "Echtes Herunterfahren; verhindert Treiber- und Dual-Boot-Probleme.",
            (Language::De, TweakId::DisableBackgroundApps) => "Stoppt Store-Apps im Hintergrund. Kann deren Benachrichtigungen pausieren.",
            (Language::De, TweakId::DisableSysMain) => "Hilft bei Festplatten (HDD) mit wenig RAM; bei SSD kaum Unterschied.",
            (Language::De, TweakId::DisableDeliveryOptP2p) => "Kein Upload deiner Leitung für Updates anderer PCs.",

            (Language::Ru, TweakId::RemoveCopilot) => "Удаляет приложение Copilot и ставит политику, чтобы не вернулось.",
            (Language::Ru, TweakId::DisableRecall) => "Запрещает Windows делать постоянные ИИ-скриншоты экрана (Win11).",
            (Language::Ru, TweakId::DisableClickToDo) => "Отключает ИИ-слой Click to Do в Windows 11.",
            (Language::Ru, TweakId::DisableEdgeCopilot) => "Убирает боковую панель Copilot внутри Edge.",
            (Language::Ru, TweakId::UpdatesSafePause) => "Отключает автозагрузку через политики; вручную обновиться можно.",
            (Language::Ru, TweakId::UpdatesFullBlock) => "Выключает wuauserv, UsoSvc, WaaSMedicSvc и задачи. Сохраняет бэкап SDDL.",
            (Language::Ru, TweakId::DisableTelemetry) => "Останавливает DiagTrack. В Home/Pro система держит минимум уровень 1.",
            (Language::Ru, TweakId::DisableAdvertisingId) => "Отключает отслеживание рекламы между приложениями.",
            (Language::Ru, TweakId::DisableActivityHistory) => "Не сохраняет и не отправляет историю действий в Microsoft.",
            (Language::Ru, TweakId::DisableFeedback) => "Убирает всплывающие просьбы оценить Windows.",
            (Language::Ru, TweakId::DisableTelemetryTasks) => "Выключает фоновые задания диагностики и совместимости.",
            (Language::Ru, TweakId::DisableWidgets) => "Убирает панель виджетов и ленту новостей с панели задач.",
            (Language::Ru, TweakId::DisableStartBingSearch) => "Поиск в Пуске ищет только на ПК, без тормозов и Bing.",
            (Language::Ru, TweakId::ClassicContextMenu) => "Полное меню правой кнопки сразу, без пункта «Показать доп. параметры».",
            (Language::Ru, TweakId::DisableAdsAndSuggestions) => "Убирает советы, рекламу в Проводнике и автоустановку мусора.",
            (Language::Ru, TweakId::DisableEdgeBackground) => "Запрещает Edge запускаться в фоне и есть память после закрытия.",
            (Language::Ru, TweakId::RemoveOneDrive) => "Удаляет OneDrive, отключает синхронизацию и убирает из Проводника без удаления ваших файлов.",
            (Language::Ru, TweakId::UltimatePerformancePlan) => "Максимум отклика CPU. Для ПК отлично, на ноутбуке быстрее садит батарею.",
            (Language::Ru, TweakId::EnableGameMode) => "Дает приоритет играм. Лучше держать включенным.",
            (Language::Ru, TweakId::DisableHibernation) => "Удаляет hiberfil.sys и освобождает несколько ГБ на диске C.",
            (Language::Ru, TweakId::DisableFastStartup) => "Делает честное выключение, без глюков драйверов и dual-boot.",
            (Language::Ru, TweakId::DisableBackgroundApps) => "Блокирует UWP-приложения в фоне. Их уведомления могут приходить с задержкой.",
            (Language::Ru, TweakId::DisableSysMain) => "Помогает на HDD со слабой ОЗУ. На SSD разница почти нулевая.",
            (Language::Ru, TweakId::DisableDeliveryOptP2p) => "Запрещает Windows раздавать обновления другим ПК через твой интернет.",

            (Language::Zh, TweakId::RemoveCopilot) => "卸载 Copilot 应用，并通过系统策略防止更新后装回来。",
            (Language::Zh, TweakId::DisableRecall) => "禁止 Windows 11 后台持续截屏记录（Recall）。",
            (Language::Zh, TweakId::DisableClickToDo) => "关闭 Windows 11 的 Click to Do AI 屏幕浮层。",
            (Language::Zh, TweakId::DisableEdgeCopilot) => "隐藏 Edge 浏览器里的 Copilot 侧边栏按钮。",
            (Language::Zh, TweakId::UpdatesSafePause) => "通过官方策略关闭自动更新，想更新时仍可手动检查。",
            (Language::Zh, TweakId::UpdatesFullBlock) => "彻底禁用更新服务与计划任务，并自动备份 SDDL 以便完整还原。",
            (Language::Zh, TweakId::DisableTelemetry) => "停止 DiagTrack 服务减少诊断上传（家庭版/专业版最低仍为 1 级）。",
            (Language::Zh, TweakId::DisableAdvertisingId) => "阻止应用通过系统广告 ID 跨应用追踪。",
            (Language::Zh, TweakId::DisableActivityHistory) => "停止记录和上传你的使用活动历史。",
            (Language::Zh, TweakId::DisableFeedback) => "不再弹出 Windows 评分和反馈提醒。",
            (Language::Zh, TweakId::DisableTelemetryTasks) => "禁用后台兼容性检查与体验改善计划任务。",
            (Language::Zh, TweakId::DisableWidgets) => "关闭任务栏小组件与资讯流，省内存。",
            (Language::Zh, TweakId::DisableStartBingSearch) => "开始菜单只搜本地文件和应用，更快且不弹网页结果。",
            (Language::Zh, TweakId::ClassicContextMenu) => "右键直接显示完整菜单，不用再点“显示更多选项”。",
            (Language::Zh, TweakId::DisableAdsAndSuggestions) => "关闭锁屏提示、推荐应用和资源管理器广告横幅。",
            (Language::Zh, TweakId::DisableEdgeBackground) => "关闭 Edge 启动增强，关掉浏览器后不再占后台内存。",
            (Language::Zh, TweakId::RemoveOneDrive) => "卸载 OneDrive、禁用同步并隐藏侧边栏入口，不会删除你的本地文件。",
            (Language::Zh, TweakId::UltimatePerformancePlan) => "减少 CPU 激进降频。台式机推荐，笔记本会更耗电。",
            (Language::Zh, TweakId::EnableGameMode) => "玩游戏时优先分配资源，建议保持开启。",
            (Language::Zh, TweakId::DisableHibernation) => "删除 hiberfil.sys，直接给 C 盘腾出好几个 GB 空间。",
            (Language::Zh, TweakId::DisableFastStartup) => "真正彻底关机，避免驱动异常和双系统冲突。",
            (Language::Zh, TweakId::DisableBackgroundApps) => "禁止商店应用后台偷跑（可能影响部分应用通知）。",
            (Language::Zh, TweakId::DisableSysMain) => "机械硬盘小内存电脑效果明显；固态硬盘收益很小。",
            (Language::Zh, TweakId::DisableDeliveryOptP2p) => "禁止 Windows 占你的上传带宽给别的电脑传更新包。",
        }
    }

    pub fn action_title(&self, action: ActionId) -> &'static str {
        match (self.lang, action) {
            (Language::PtBr, ActionId::CleanTempFiles) => "Limpar arquivos temporários",
            (Language::PtBr, ActionId::CleanUpdateCache) => "Limpar cache do Windows Update",
            (Language::PtBr, ActionId::EmptyRecycleBin) => "Esvaziar Lixeira",
            (Language::PtBr, ActionId::CleanupWinSxs) => "Limpeza segura WinSxS (DISM)",
            (Language::PtBr, ActionId::CreateRestorePoint) => "Criar Ponto de Restauração",
            (Language::PtBr, ActionId::RemoveBloatwareAppx) => "Remover apps pré-instalados inúteis",
            (Language::PtBr, ActionId::FlushDns) => "Limpar cache DNS",
            (Language::PtBr, ActionId::ResetNetworkStack) => "Resetar Winsock e TCP/IP",
            (Language::PtBr, ActionId::SetDnsCloudflare) => "Cloudflare (1.1.1.1)",
            (Language::PtBr, ActionId::SetDnsGoogle) => "Google (8.8.8.8)",
            (Language::PtBr, ActionId::SetDnsQuad9) => "Quad9 (9.9.9.9)",
            (Language::PtBr, ActionId::SetDnsDhcp) => "Automático (DHCP)",
            (Language::PtBr, ActionId::RestartExplorer) => "Reiniciar Explorer",

            (Language::En, ActionId::CleanTempFiles) => "Clean temp files",
            (Language::En, ActionId::CleanUpdateCache) => "Clear Windows Update cache",
            (Language::En, ActionId::EmptyRecycleBin) => "Empty Recycle Bin",
            (Language::En, ActionId::CleanupWinSxs) => "Safe WinSxS cleanup (DISM)",
            (Language::En, ActionId::CreateRestorePoint) => "Create Restore Point",
            (Language::En, ActionId::RemoveBloatwareAppx) => "Remove preinstalled bloatware",
            (Language::En, ActionId::FlushDns) => "Flush DNS cache",
            (Language::En, ActionId::ResetNetworkStack) => "Reset Winsock & TCP/IP",
            (Language::En, ActionId::SetDnsCloudflare) => "Cloudflare (1.1.1.1)",
            (Language::En, ActionId::SetDnsGoogle) => "Google (8.8.8.8)",
            (Language::En, ActionId::SetDnsQuad9) => "Quad9 (9.9.9.9)",
            (Language::En, ActionId::SetDnsDhcp) => "Automatic (DHCP)",
            (Language::En, ActionId::RestartExplorer) => "Restart Explorer",

            (Language::Es, ActionId::CleanTempFiles) => "Limpiar archivos temporales",
            (Language::Es, ActionId::CleanUpdateCache) => "Limpiar caché de Updates",
            (Language::Es, ActionId::EmptyRecycleBin) => "Vaciar Papelera",
            (Language::Es, ActionId::CleanupWinSxs) => "Limpieza segura WinSxS (DISM)",
            (Language::Es, ActionId::CreateRestorePoint) => "Crear Punto de Restauración",
            (Language::Es, ActionId::RemoveBloatwareAppx) => "Quitar apps preinstaladas",
            (Language::Es, ActionId::FlushDns) => "Vaciar caché DNS",
            (Language::Es, ActionId::ResetNetworkStack) => "Reiniciar Winsock y TCP/IP",
            (Language::Es, ActionId::SetDnsCloudflare) => "Cloudflare (1.1.1.1)",
            (Language::Es, ActionId::SetDnsGoogle) => "Google (8.8.8.8)",
            (Language::Es, ActionId::SetDnsQuad9) => "Quad9 (9.9.9.9)",
            (Language::Es, ActionId::SetDnsDhcp) => "Automático (DHCP)",
            (Language::Es, ActionId::RestartExplorer) => "Reiniciar Explorador",

            (Language::De, ActionId::CleanTempFiles) => "Temporäre Dateien löschen",
            (Language::De, ActionId::CleanUpdateCache) => "Update-Cache leeren",
            (Language::De, ActionId::EmptyRecycleBin) => "Papierkorb leeren",
            (Language::De, ActionId::CleanupWinSxs) => "WinSxS sicher bereinigen (DISM)",
            (Language::De, ActionId::CreateRestorePoint) => "Wiederherstellungspunkt anlegen",
            (Language::De, ActionId::RemoveBloatwareAppx) => "Vorinstallierte Bloatware entfernen",
            (Language::De, ActionId::FlushDns) => "DNS-Cache leeren",
            (Language::De, ActionId::ResetNetworkStack) => "Winsock & TCP/IP zurücksetzen",
            (Language::De, ActionId::SetDnsCloudflare) => "Cloudflare (1.1.1.1)",
            (Language::De, ActionId::SetDnsGoogle) => "Google (8.8.8.8)",
            (Language::De, ActionId::SetDnsQuad9) => "Quad9 (9.9.9.9)",
            (Language::De, ActionId::SetDnsDhcp) => "Automatisch (DHCP)",
            (Language::De, ActionId::RestartExplorer) => "Explorer neu starten",

            (Language::Ru, ActionId::CleanTempFiles) => "Очистить временные файлы",
            (Language::Ru, ActionId::CleanUpdateCache) => "Очистить кэш обновлений",
            (Language::Ru, ActionId::EmptyRecycleBin) => "Очистить корзину",
            (Language::Ru, ActionId::CleanupWinSxs) => "Очистка WinSxS (DISM)",
            (Language::Ru, ActionId::CreateRestorePoint) => "Создать точку восстановления",
            (Language::Ru, ActionId::RemoveBloatwareAppx) => "Удалить лишние встроенные приложения",
            (Language::Ru, ActionId::FlushDns) => "Сбросить кэш DNS",
            (Language::Ru, ActionId::ResetNetworkStack) => "Сброс Winsock и TCP/IP",
            (Language::Ru, ActionId::SetDnsCloudflare) => "Cloudflare (1.1.1.1)",
            (Language::Ru, ActionId::SetDnsGoogle) => "Google (8.8.8.8)",
            (Language::Ru, ActionId::SetDnsQuad9) => "Quad9 (9.9.9.9)",
            (Language::Ru, ActionId::SetDnsDhcp) => "Авто (DHCP)",
            (Language::Ru, ActionId::RestartExplorer) => "Перезапустить Проводник",

            (Language::Zh, ActionId::CleanTempFiles) => "清理临时文件",
            (Language::Zh, ActionId::CleanUpdateCache) => "清理更新下载缓存",
            (Language::Zh, ActionId::EmptyRecycleBin) => "清空回收站",
            (Language::Zh, ActionId::CleanupWinSxs) => "安全清理 WinSxS 组件 (DISM)",
            (Language::Zh, ActionId::CreateRestorePoint) => "创建系统还原点",
            (Language::Zh, ActionId::RemoveBloatwareAppx) => "卸载预装臃肿应用",
            (Language::Zh, ActionId::FlushDns) => "刷新 DNS 缓存",
            (Language::Zh, ActionId::ResetNetworkStack) => "重置 Winsock 与 TCP/IP",
            (Language::Zh, ActionId::SetDnsCloudflare) => "Cloudflare (1.1.1.1)",
            (Language::Zh, ActionId::SetDnsGoogle) => "Google (8.8.8.8)",
            (Language::Zh, ActionId::SetDnsQuad9) => "Quad9 (9.9.9.9)",
            (Language::Zh, ActionId::SetDnsDhcp) => "自动获取 (DHCP)",
            (Language::Zh, ActionId::RestartExplorer) => "重启资源管理器",
        }
    }

    pub fn action_desc(&self, action: ActionId) -> &'static str {
        match (self.lang, action) {
            (Language::PtBr, ActionId::CleanTempFiles) => "Apaga lixo em %TEMP% e C:\\Windows\\Temp ignorando arquivos em uso.",
            (Language::PtBr, ActionId::CleanUpdateCache) => "Limpa pacotes antigos baixados em SoftwareDistribution\\Download.",
            (Language::PtBr, ActionId::EmptyRecycleBin) => "Esvazia a lixeira de todas as unidades direto pelo Windows.",
            (Language::PtBr, ActionId::CleanupWinSxs) => "Remove versões antigas de componentes sem impedir desinstalar updates.",
            (Language::PtBr, ActionId::CreateRestorePoint) => "Cria um ponto de segurança nativo do Windows antes de mexer no sistema.",
            (Language::PtBr, ActionId::RemoveBloatwareAppx) => "Remove apenas apps inúteis curados; mantém Store, Winget e componentes críticos intactos.",
            (Language::PtBr, ActionId::FlushDns) => "Limpa endereços antigos em cache para resolver falhas de sites.",
            (Language::PtBr, ActionId::ResetNetworkStack) => "Repara rede corrompida (pede reinício; zera IP estático se você usar).",
            (Language::PtBr, _) => "",

            (Language::En, ActionId::CleanTempFiles) => "Clears %TEMP% and C:\\Windows\\Temp while skipping in-use files.",
            (Language::En, ActionId::CleanUpdateCache) => "Deletes old downloaded packages inside SoftwareDistribution\\Download.",
            (Language::En, ActionId::EmptyRecycleBin) => "Empties the Recycle Bin across all drives silently.",
            (Language::En, ActionId::CleanupWinSxs) => "Cleans superseded system components safely without locking rollback.",
            (Language::En, ActionId::CreateRestorePoint) => "Creates a native Windows restore point before making big changes.",
            (Language::En, ActionId::RemoveBloatwareAppx) => "Removes curated bloat only; keeps Microsoft Store, Winget and core system apps safe.",
            (Language::En, ActionId::FlushDns) => "Clears stale DNS records to fix slow or broken domain lookups.",
            (Language::En, ActionId::ResetNetworkStack) => "Repairs broken networking (needs reboot; clears static IP if set).",
            (Language::En, _) => "",

            (Language::Es, ActionId::CleanTempFiles) => "Borra %TEMP% y C:\\Windows\\Temp saltando archivos en uso.",
            (Language::Es, ActionId::CleanUpdateCache) => "Elimina paquetes viejos de SoftwareDistribution\\Download.",
            (Language::Es, ActionId::EmptyRecycleBin) => "Vacía la papelera de todas las unidades al instante.",
            (Language::Es, ActionId::CleanupWinSxs) => "Limpia componentes viejos sin bloquear la desinstalación de parches.",
            (Language::Es, ActionId::CreateRestorePoint) => "Guarda un punto de restauración nativo antes de tocar el sistema.",
            (Language::Es, ActionId::RemoveBloatwareAppx) => "Quita solo apps prescindibles; mantiene Store, Winget y el sistema intactos.",
            (Language::Es, ActionId::FlushDns) => "Limpia registros DNS viejos para corregir fallos de conexión.",
            (Language::Es, ActionId::ResetNetworkStack) => "Repara la red (requiere reiniciar; borra IP estática si usas).",
            (Language::Es, _) => "",

            (Language::De, ActionId::CleanTempFiles) => "Löscht %TEMP% und C:\\Windows\\Temp, offene Dateien bleiben unberührt.",
            (Language::De, ActionId::CleanUpdateCache) => "Leert alte Update-Pakete unter SoftwareDistribution\\Download.",
            (Language::De, ActionId::EmptyRecycleBin) => "Leert den Papierkorb auf allen Laufwerken sofort.",
            (Language::De, ActionId::CleanupWinSxs) => "Räumt veraltete Komponenten sicher über DISM auf.",
            (Language::De, ActionId::CreateRestorePoint) => "Legt einen Windows-Wiederherstellungspunkt zur Sicherheit an.",
            (Language::De, ActionId::RemoveBloatwareAppx) => "Entfernt nur unnötige Apps; Store, Winget und Kernkomponenten bleiben sicher.",
            (Language::De, ActionId::FlushDns) => "Leert den DNS-Zwischenspeicher bei Verbindungsproblemen.",
            (Language::De, ActionId::ResetNetworkStack) => "Repariert den Netzwerk-Stack (Neustart nötig; setzt statische IP zurück).",
            (Language::De, _) => "",

            (Language::Ru, ActionId::CleanTempFiles) => "Очищает %TEMP% и C:\\Windows\\Temp, пропуская занятые файлы.",
            (Language::Ru, ActionId::CleanUpdateCache) => "Удаляет старые файлы из SoftwareDistribution\\Download.",
            (Language::Ru, ActionId::EmptyRecycleBin) => "Очищает корзину на всех дисках без лишних окон.",
            (Language::Ru, ActionId::CleanupWinSxs) => "Безопасно чистит устаревшие компоненты через DISM.",
            (Language::Ru, ActionId::CreateRestorePoint) => "Создает системную точку восстановления перед настройкой.",
            (Language::Ru, ActionId::RemoveBloatwareAppx) => "Удаляет только проверенный мусор; Store, Winget и системные пакеты не трогает.",
            (Language::Ru, ActionId::FlushDns) => "Сбрасывает кэш DNS, если сайты открываются с ошибкой.",
            (Language::Ru, ActionId::ResetNetworkStack) => "Чинит сломанную сеть (нужна перезагрузка; сбросит статический IP).",
            (Language::Ru, _) => "",

            (Language::Zh, ActionId::CleanTempFiles) => "清理 %TEMP% 和系统临时目录，正在使用的文件会自动跳过。",
            (Language::Zh, ActionId::CleanUpdateCache) => "清理 SoftwareDistribution\\Download 里的旧更新包。",
            (Language::Zh, ActionId::EmptyRecycleBin) => "直接清空所有磁盘的回收站。",
            (Language::Zh, ActionId::CleanupWinSxs) => "通过 DISM 安全清理旧组件，不影响卸载已装补丁。",
            (Language::Zh, ActionId::CreateRestorePoint) => "调整系统前先建个原生还原点，更安心。",
            (Language::Zh, ActionId::RemoveBloatwareAppx) => "只清理白名单外的预装软件，完整保留商店、Winget 和系统核心组件。",
            (Language::Zh, ActionId::FlushDns) => "清理旧 DNS 缓存，解决网页打不开或解析慢的问题。",
            (Language::Zh, ActionId::ResetNetworkStack) => "修复网络异常（需重启；如设置了静态 IP 会被重置）。",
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
            (Language::Ru, RiskLevel::Advanced) => "Продвинутый",
            (Language::Zh, RiskLevel::Safe) => "安全",
            (Language::Zh, RiskLevel::Advanced) => "高级",
        }
    }

    pub fn search_placeholder(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Buscar opção... (Ctrl+F)",
            Language::En => "Search tweaks... (Ctrl+F)",
            Language::Es => "Buscar ajuste... (Ctrl+F)",
            Language::De => "Option suchen... (Ctrl+F)",
            Language::Ru => "Поиск опций... (Ctrl+F)",
            Language::Zh => "搜索优化项... (Ctrl+F)",
        }
    }

    pub fn btn_run(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Executar",
            Language::En => "Run",
            Language::Es => "Ejecutar",
            Language::De => "Starten",
            Language::Ru => "Запустить",
            Language::Zh => "立即执行",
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
            Language::De => "Zurück",
            Language::Ru => "Откатить",
            Language::Zh => "还原",
        }
    }

    pub fn btn_revert_all(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Restaurar Tudo",
            Language::En => "Restore All",
            Language::Es => "Restaurar Todo",
            Language::De => "Alles zurücksetzen",
            Language::Ru => "Вернуть всё",
            Language::Zh => "全部还原",
        }
    }

    pub fn btn_rescan(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Reescanear",
            Language::En => "Rescan",
            Language::Es => "Reescanear",
            Language::De => "Neu prüfen",
            Language::Ru => "Проверить",
            Language::Zh => "重新扫描",
        }
    }

    pub fn btn_export(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Exportar",
            Language::En => "Export",
            Language::Es => "Exportar",
            Language::De => "Exportieren",
            Language::Ru => "Экспорт",
            Language::Zh => "导出配置",
        }
    }

    pub fn btn_import(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Importar",
            Language::En => "Import",
            Language::Es => "Importar",
            Language::De => "Importieren",
            Language::Ru => "Импорт",
            Language::Zh => "导入配置",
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
            Language::Zh => "确认继续",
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
            Language::En => "Active tweaks",
            Language::Es => "Ajustes activos",
            Language::De => "Aktive Tweaks",
            Language::Ru => "Активных опций",
            Language::Zh => "已启用优化",
        }
    }

    pub fn status_backups(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Backups salvos",
            Language::En => "Saved backups",
            Language::Es => "Copias guardadas",
            Language::De => "Backups bereit",
            Language::Ru => "Сохранено бэкапов",
            Language::Zh => "已存备份项",
        }
    }

    pub fn status_memory(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Memória RAM",
            Language::En => "System RAM",
            Language::Es => "Memoria RAM",
            Language::De => "Arbeitsspeicher",
            Language::Ru => "Память ОЗУ",
            Language::Zh => "内存占用",
        }
    }

    pub fn status_dns(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "DNS atual",
            Language::En => "Current DNS",
            Language::Es => "DNS actual",
            Language::De => "Aktueller DNS",
            Language::Ru => "Текущий DNS",
            Language::Zh => "当前 DNS",
        }
    }

    pub fn admin_badge_warn(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Sem permissão Admin — abra como Administrador",
            Language::En => "No Admin rights — run as Administrator",
            Language::Es => "Sin permisos de Admin — ejecuta como Administrador",
            Language::De => "Keine Admin-Rechte — als Administrator starten",
            Language::Ru => "Нет прав администратора — запустите от имени админа",
            Language::Zh => "未获取管理员权限，请以管理员身份运行",
        }
    }

    pub fn working_label(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Aplicando...",
            Language::En => "Working...",
            Language::Es => "Aplicando...",
            Language::De => "Wird ausgeführt...",
            Language::Ru => "Выполняется...",
            Language::Zh => "正在执行...",
        }
    }

    pub fn win11_only_note(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Recurso exclusivo do Windows 11",
            Language::En => "Windows 11 only",
            Language::Es => "Solo Windows 11",
            Language::De => "Nur Windows 11",
            Language::Ru => "Только для Windows 11",
            Language::Zh => "仅限 Windows 11",
        }
    }

    pub fn bloat_found_label(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr => format!("{} apps detectados", count),
            Language::En => format!("{} apps detected", count),
            Language::Es => format!("{} apps detectadas", count),
            Language::De => format!("{} Apps erkannt", count),
            Language::Ru => format!("Найдено приложений: {}", count),
            Language::Zh => format!("检测到 {} 个可清理应用", count),
        }
    }

    pub fn onedrive_warning_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Remover OneDrive 100% pela raiz?",
            Language::En => "Completely purge Microsoft OneDrive?",
            Language::Es => "¿Eliminar OneDrive por completo?",
            Language::De => "Microsoft OneDrive komplett entfernen?",
            Language::Ru => "Полностью удалить Microsoft OneDrive?",
            Language::Zh => "确认彻底卸载 Microsoft OneDrive？",
        }
    }

    pub fn onedrive_warning_body(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Isso desinstala o OneDrive, apaga tarefas agendadas, pastas do programa, atalhos, entradas do Registro (incluindo perfil padrão) e bloqueia a reinstalação por política. Seus documentos locais dentro da pasta do usuário NÃO são apagados.",
            Language::En => "This uninstalls OneDrive, deletes its scheduled tasks, program folders, shortcuts, registry entries (including default user profile) and blocks reinstall via policy. Your personal files inside the user folder are NOT deleted.",
            Language::Es => "Desinstala OneDrive, borra tareas programadas, carpetas del programa, accesos directos y entradas del Registro (incluido usuario por defecto) y bloquea que vuelva. Tus archivos personales NO se borran.",
            Language::De => "Deinstalliert OneDrive, löscht Aufgaben, Programmordner, Verknüpfungen und Registry-Einträge (inkl. Standardprofil) und blockiert die Neuinstallation. Deine persönlichen Dateien bleiben erhalten.",
            Language::Ru => "Удалит OneDrive, задачи планировщика, папки программы, ярлыки, ветки реестра (включая профиль по умолчанию) и заблокирует возврат политикой. Ваши личные файлы НЕ удаляются.",
            Language::Zh => "此操作会卸载 OneDrive、清理计划任务、程序目录、快捷方式及注册表残留（含默认用户配置），并通过策略防止重装。你用户文件夹里的个人文档不会被删除。",
        }
    }

    pub fn full_block_warning_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Bloquear Windows Update por completo?",
            Language::En => "Completely block Windows Update?",
            Language::Es => "¿Bloquear Windows Update por completo?",
            Language::De => "Windows Update komplett blockieren?",
            Language::Ru => "Полностью заблокировать Windows Update?",
            Language::Zh => "确认彻底禁用 Windows 更新？",
        }
    }

    pub fn full_block_warning_body(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Isso desativa wuauserv, UsoSvc, WaaSMedicSvc e tarefas agendadas. Seu PC não receberá correções de segurança e a Microsoft Store pode parar de baixar apps até você reverter. O backup original (incluindo permissões SDDL) será salvo automaticamente.",
            Language::En => "This disables wuauserv, UsoSvc, WaaSMedicSvc and scheduled tasks. Your PC will stop receiving security patches and Microsoft Store downloads may stop working until reverted. Original states and SDDL permissions are backed up automatically.",
            Language::Es => "Esto desactiva wuauserv, UsoSvc, WaaSMedicSvc y tareas programadas. No recibirás parches de seguridad y Microsoft Store puede fallar hasta revertirlo. Guardamos copia automática del estado y permisos SDDL.",
            Language::De => "Deaktiviert wuauserv, UsoSvc, WaaSMedicSvc und geplante Aufgaben. Sicherheitsupdates und der Microsoft Store funktionieren erst nach dem Zurücksetzen wieder. Originalzustand und SDDL werden automatisch gesichert.",
            Language::Ru => "Будут отключены wuauserv, UsoSvc, WaaSMedicSvc и задачи. ПК перестанет получать обновления безопасности, а Microsoft Store может перестать качать приложения до отката. Бэкап состояния и SDDL сохранится автоматически.",
            Language::Zh => "此操作会停用 wuauserv、UsoSvc、WaaSMedicSvc 与计划任务。还原前系统将不再接收安全补丁，微软商店下载也可能受影响。原始状态和 SDDL 权限会自动备份，可随时还原。",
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
            Language::PtBr => "Perfis prontos em 1 clique",
            Language::En => "One-click profiles",
            Language::Es => "Perfiles en 1 clic",
            Language::De => "1-Klick-Profile",
            Language::Ru => "Готовые профили в 1 клик",
            Language::Zh => "一键预设方案",
        }
    }

    pub fn dns_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Troca rápida de DNS",
            Language::En => "Quick DNS switch",
            Language::Es => "Cambio rápido de DNS",
            Language::De => "Schneller DNS-Wechsel",
            Language::Ru => "Быстрая смена DNS",
            Language::Zh => "快速切换 DNS",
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

    pub fn theme_desc(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Claro, escuro ou igual ao Windows",
            Language::En => "Light, dark or same as Windows",
            Language::Es => "Claro, oscuro o igual que Windows",
            Language::De => "Hell, dunkel oder wie Windows",
            Language::Ru => "Светлая, тёмная или как в Windows",
            Language::Zh => "浅色、深色或跟随 Windows",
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

    pub fn language_desc(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Idioma de todos os textos do app",
            Language::En => "Language used across the app",
            Language::Es => "Idioma de todos los textos de la app",
            Language::De => "Sprache aller Texte in der App",
            Language::Ru => "Язык всех текстов приложения",
            Language::Zh => "应用内所有文字的语言",
        }
    }

    pub fn profile_heading(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Perfil",
            Language::En => "Profile",
            Language::Es => "Perfil",
            Language::De => "Profil",
            Language::Ru => "Профиль",
            Language::Zh => "配置文件",
        }
    }

    pub fn profile_row_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Salvar ou carregar otimizações",
            Language::En => "Save or load tweaks",
            Language::Es => "Guardar o cargar ajustes",
            Language::De => "Optionen speichern oder laden",
            Language::Ru => "Сохранить или загрузить опции",
            Language::Zh => "保存或载入优化项",
        }
    }

    pub fn profile_row_desc(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Exporte suas escolhas para um arquivo e aplique em outro PC.",
            Language::En => "Export your choices to a file and apply them on another PC.",
            Language::Es => "Exporta tus ajustes a un archivo y aplícalos en otro PC.",
            Language::De => "Exportiere deine Auswahl in eine Datei und nutze sie auf einem anderen PC.",
            Language::Ru => "Сохраните выбор в файл и примените его на другом ПК.",
            Language::Zh => "把当前选择导出为文件，可在其他电脑上导入。",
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
            Language::PtBr => "Antes de cada mudança o estado original é salvo. Restaure tudo de uma vez quando quiser.",
            Language::En => "The original state is saved before every change. Restore everything at once anytime.",
            Language::Es => "Antes de cada cambio se guarda el estado original. Restaura todo de una vez cuando quieras.",
            Language::De => "Vor jeder Änderung wird der Originalzustand gesichert. Setze jederzeit alles auf einmal zurück.",
            Language::Ru => "Перед каждым изменением сохраняется исходное состояние. Верните всё одним нажатием.",
            Language::Zh => "每次改动前都会保存原始状态，可随时一键全部还原。",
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
            Language::PtBr => "Buscar opção",
            Language::En => "Search tweaks",
            Language::Es => "Buscar ajuste",
            Language::De => "Option suchen",
            Language::Ru => "Поиск опций",
            Language::Zh => "搜索优化项",
        }
    }

    pub fn shortcut_rescan(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Reescanear o Windows",
            Language::En => "Rescan Windows",
            Language::Es => "Reescanear Windows",
            Language::De => "Windows neu prüfen",
            Language::Ru => "Проверить Windows заново",
            Language::Zh => "重新扫描系统",
        }
    }

    pub fn shortcut_undo(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Desfazer a última mudança",
            Language::En => "Undo the last change",
            Language::Es => "Deshacer el último cambio",
            Language::De => "Letzte Änderung rückgängig machen",
            Language::Ru => "Отменить последнее изменение",
            Language::Zh => "撤销上一次改动",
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
            Language::PtBr => "Ir para uma categoria",
            Language::En => "Go to a category",
            Language::Es => "Ir a una categoría",
            Language::De => "Zu einer Kategorie wechseln",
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
            Language::PtBr => "Limpar busca ou fechar aviso",
            Language::En => "Clear search or close dialog",
            Language::Es => "Limpiar búsqueda o cerrar aviso",
            Language::De => "Suche leeren oder Dialog schließen",
            Language::Ru => "Очистить поиск или закрыть окно",
            Language::Zh => "清空搜索或关闭弹窗",
        }
    }

    pub fn search_results_title(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Resultados da busca",
            Language::En => "Search results",
            Language::Es => "Resultados de búsqueda",
            Language::De => "Suchergebnisse",
            Language::Ru => "Результаты поиска",
            Language::Zh => "搜索结果",
        }
    }

    pub fn search_no_results(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Nenhuma opção encontrada",
            Language::En => "No matching options",
            Language::Es => "No se encontraron opciones",
            Language::De => "Keine passende Option gefunden",
            Language::Ru => "Ничего не найдено",
            Language::Zh => "没有找到相关选项",
        }
    }

    pub fn toast_tweak_done(&self, id: TweakId, enabled: bool) -> String {
        let name = self.tweak_title(id);
        match (self.lang, enabled) {
            (Language::PtBr, true) => format!("Ativado: {}", name),
            (Language::PtBr, false) => format!("Revertido: {}", name),
            (Language::En, true) => format!("Applied: {}", name),
            (Language::En, false) => format!("Reverted: {}", name),
            (Language::Es, true) => format!("Activado: {}", name),
            (Language::Es, false) => format!("Revertido: {}", name),
            (Language::De, true) => format!("Aktiviert: {}", name),
            (Language::De, false) => format!("Zurückgesetzt: {}", name),
            (Language::Ru, true) => format!("Включено: {}", name),
            (Language::Ru, false) => format!("Откачено: {}", name),
            (Language::Zh, true) => format!("已启用：{}", name),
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
            format!("{} — {}", name, detail)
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
            Language::PtBr => format!("{} itens restaurados do backup", count),
            Language::En => format!("{} items restored from backup", count),
            Language::Es => format!("{} elementos restaurados", count),
            Language::De => format!("{} Einträge wiederhergestellt", count),
            Language::Ru => format!("Восстановлено пунктов: {}", count),
            Language::Zh => format!("已从备份还原 {} 项设置", count),
        }
    }

    pub fn toast_imported(&self, count: usize) -> String {
        match self.lang {
            Language::PtBr => format!("Perfil importado ({} ajustes)", count),
            Language::En => format!("Profile imported ({} tweaks)", count),
            Language::Es => format!("Perfil importado ({} ajustes)", count),
            Language::De => format!("Profil importiert ({} Optionen)", count),
            Language::Ru => format!("Профиль импортирован ({} опций)", count),
            Language::Zh => format!("已导入配置（{} 项）", count),
        }
    }

    pub fn toast_exported(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Perfil exportado com sucesso",
            Language::En => "Profile exported",
            Language::Es => "Perfil exportado",
            Language::De => "Profil exportiert",
            Language::Ru => "Профиль экспортирован",
            Language::Zh => "配置已导出",
        }
    }

    pub fn toast_synced(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Estado do Windows atualizado",
            Language::En => "Windows state refreshed",
            Language::Es => "Estado de Windows actualizado",
            Language::De => "Windows-Status aktualisiert",
            Language::Ru => "Состояние Windows обновлено",
            Language::Zh => "已刷新 Windows 当前状态",
        }
    }
}
