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

            (Language::En, Category::Overview) => "Home",
            (Language::En, Category::AiCopilot) => "AI and Copilot",
            (Language::En, Category::WindowsUpdate) => "Windows Update",
            (Language::En, Category::Privacy) => "Privacy",
            (Language::En, Category::DebloatUi) => "Apps and interface",
            (Language::En, Category::Performance) => "Performance",
            (Language::En, Category::Maintenance) => "Cleanup",
            (Language::En, Category::Network) => "Network",
            (Language::En, Category::Apps) => "Installed apps",

            (Language::Es, Category::Overview) => "Inicio",
            (Language::Es, Category::AiCopilot) => "IA y Copilot",
            (Language::Es, Category::WindowsUpdate) => "Windows Update",
            (Language::Es, Category::Privacy) => "Privacidad",
            (Language::Es, Category::DebloatUi) => "Apps y apariencia",
            (Language::Es, Category::Performance) => "Rendimiento",
            (Language::Es, Category::Maintenance) => "Limpieza",
            (Language::Es, Category::Network) => "Red",
            (Language::Es, Category::Apps) => "Aplicaciones",

            (Language::De, Category::Overview) => "Start",
            (Language::De, Category::AiCopilot) => "KI und Copilot",
            (Language::De, Category::WindowsUpdate) => "Windows Update",
            (Language::De, Category::Privacy) => "Datenschutz",
            (Language::De, Category::DebloatUi) => "Apps und Oberfläche",
            (Language::De, Category::Performance) => "Leistung",
            (Language::De, Category::Maintenance) => "Bereinigung",
            (Language::De, Category::Network) => "Netzwerk",
            (Language::De, Category::Apps) => "Installierte Apps",

            (Language::Ru, Category::Overview) => "Главная",
            (Language::Ru, Category::AiCopilot) => "ИИ и Copilot",
            (Language::Ru, Category::WindowsUpdate) => "Обновления",
            (Language::Ru, Category::Privacy) => "Приватность",
            (Language::Ru, Category::DebloatUi) => "Приложения и вид",
            (Language::Ru, Category::Performance) => "Производительность",
            (Language::Ru, Category::Maintenance) => "Очистка",
            (Language::Ru, Category::Network) => "Сеть",
            (Language::Ru, Category::Apps) => "Все приложения",

            (Language::Zh, Category::Overview) => "主页",
            (Language::Zh, Category::AiCopilot) => "AI 与 Copilot",
            (Language::Zh, Category::WindowsUpdate) => "Windows 更新",
            (Language::Zh, Category::Privacy) => "隐私",
            (Language::Zh, Category::DebloatUi) => "应用与界面",
            (Language::Zh, Category::Performance) => "性能",
            (Language::Zh, Category::Maintenance) => "清理",
            (Language::Zh, Category::Network) => "网络",
            (Language::Zh, Category::Apps) => "已安装应用",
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
            (Language::PtBr, TweakId::RemoveCopilot) => "Desinstala o Copilot e impede que ele volte",
            (Language::PtBr, TweakId::DisableRecall) => "Impede que o Windows salve capturas da sua tela",
            (Language::PtBr, TweakId::DisableClickToDo) => "Desliga as ações de IA sobre o que está na tela",
            (Language::PtBr, TweakId::DisableEdgeCopilot) => "Esconde o botão e a barra lateral do Copilot no Edge",
            (Language::PtBr, TweakId::UpdatesSafePause) => "Nada é baixado sozinho. Você ainda pode atualizar quando quiser.",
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
            (Language::En, TweakId::UpdatesSafePause) => "Nothing downloads on its own. You can still update anytime.",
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
            (Language::Es, TweakId::UpdatesSafePause) => "No se descarga nada solo. Puedes actualizar cuando quieras.",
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
            (Language::De, TweakId::UpdatesSafePause) => "Nichts wird automatisch heruntergeladen. Sie können jederzeit manuell aktualisieren.",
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
            (Language::Ru, TweakId::UpdatesSafePause) => "Ничего не скачивается само. Обновиться можно в любой момент.",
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
            (Language::Zh, TweakId::UpdatesSafePause) => "不再自动下载，需要时仍可手动更新",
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

    pub fn win11_only_note(&self) -> &'static str {
        match self.lang {
            Language::PtBr => "Só Windows 11",
            Language::En => "Windows 11 only",
            Language::Es => "Solo Windows 11",
            Language::De => "Nur Windows 11",
            Language::Ru => "Только Windows 11",
            Language::Zh => "仅限 Windows 11",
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
            Language::PtBr => "O OneDrive será desinstalado e não poderá voltar sozinho. Seus arquivos locais continuam no PC.",
            Language::En => "OneDrive will be uninstalled and blocked from coming back. Your local files stay on your PC.",
            Language::Es => "OneDrive se desinstalará y no podrá volver solo. Tus archivos locales se quedan en el PC.",
            Language::De => "OneDrive wird deinstalliert und nicht automatisch neu installiert. Ihre lokalen Dateien bleiben auf dem PC.",
            Language::Ru => "OneDrive будет удалён и не сможет вернуться сам. Ваши локальные файлы останутся на ПК.",
            Language::Zh => "OneDrive 将被卸载，并且不会自动装回。你的本地文件会保留在电脑上。",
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
            Language::PtBr => "O app será removido de todas as contas deste PC.",
            Language::En => "The app will be removed from every account on this PC.",
            Language::Es => "La aplicación se quitará de todas las cuentas de este PC.",
            Language::De => "Die App wird von allen Konten auf diesem PC entfernt.",
            Language::Ru => "Приложение будет удалено для всех учётных записей на этом ПК.",
            Language::Zh => "将从此电脑上的所有帐户中删除该应用。",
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
}
