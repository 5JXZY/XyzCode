//! Lightweight 100% Pure-Rust 5-Language UI Localization (`ZhCn`, `En`, `ZhTw`, `Ja`, `Ko`).
//! Zero external JSON/runtime files, zero per-frame allocations, instant live language switching.

use chrono::Timelike;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UiLanguage {
    #[default]
    ZhCn,
    En,
    ZhTw,
    Ja,
    Ko,
}

impl UiLanguage {
    pub fn all() -> &'static [Self] {
        &[Self::ZhCn, Self::En, Self::ZhTw, Self::Ja, Self::Ko]
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::En => "en",
            Self::ZhTw => "zh-TW",
            Self::Ja => "ja",
            Self::Ko => "ko",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "en" | "en-us" | "en-gb" => Self::En,
            "zh-tw" | "zh-hk" | "zh-hant" => Self::ZhTw,
            "ja" | "ja-jp" => Self::Ja,
            "ko" | "ko-kr" => Self::Ko,
            _ => Self::ZhCn,
        }
    }

    /// Best-effort OS locale hint for initial highlight on first run.
    pub fn detect_system_default() -> Self {
        for var in ["LANG", "LC_ALL", "LC_MESSAGES"] {
            if let Ok(v) = std::env::var(var) {
                let low = v.to_ascii_lowercase();
                if low.starts_with("ja") {
                    return Self::Ja;
                }
                if low.starts_with("ko") {
                    return Self::Ko;
                }
                if low.starts_with("zh_tw") || low.starts_with("zh-tw") || low.starts_with("zh_hk") {
                    return Self::ZhTw;
                }
                if low.starts_with("zh") {
                    return Self::ZhCn;
                }
                if low.starts_with("en") {
                    return Self::En;
                }
            }
        }
        Self::ZhCn
    }

    pub fn native_name(&self) -> &'static str {
        match self {
            Self::ZhCn => "简体中文",
            Self::En => "English",
            Self::ZhTw => "繁體中文",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
        }
    }

    pub fn short_badge(&self) -> &'static str {
        match self {
            Self::ZhCn => "简",
            Self::En => "EN",
            Self::ZhTw => "繁",
            Self::Ja => "日",
            Self::Ko => "한",
        }
    }

    /// Warm, human-centric time-of-day greeting for the Welcome Hero.
    pub fn time_greeting(&self) -> &'static str {
        let hour = chrono::Local::now().hour();
        match (self, hour) {
            (Self::ZhCn, 5..=11) => "早上好，今天想推进什么？",
            (Self::ZhCn, 12..=17) => "下午好，今天想推进什么？",
            (Self::ZhCn, 18..=22) => "晚上好，今天想推进什么？",
            (Self::ZhCn, _) => "夜深了，轻声推进并注意休息",

            (Self::En, 5..=11) => "Good morning — what shall we build?",
            (Self::En, 12..=17) => "Good afternoon — what shall we build?",
            (Self::En, 18..=22) => "Good evening — what shall we build?",
            (Self::En, _) => "Working late? Take it easy — ready when you are",

            (Self::ZhTw, 5..=11) => "早安，今天想推進什麼？",
            (Self::ZhTw, 12..=17) => "午安，今天想推進什麼？",
            (Self::ZhTw, 18..=22) => "晚安，今天想推進什麼？",
            (Self::ZhTw, _) => "夜深了，輕鬆推進並記得休息",

            (Self::Ja, 5..=11) => "おはようございます。何を進めますか？",
            (Self::Ja, 12..=17) => "こんにちは。何を進めますか？",
            (Self::Ja, 18..=22) => "こんばんは。何を進めますか？",
            (Self::Ja, _) => "深夜のお作業お疲れさまです。無理せずどうぞ",

            (Self::Ko, 5..=11) => "좋은 아침입니다. 무엇을 진행할까요?",
            (Self::Ko, 12..=17) => "좋은 오후입니다. 무엇을 진행할까요?",
            (Self::Ko, 18..=22) => "좋은 저녁입니다. 무엇을 진행할까요?",
            (Self::Ko, _) => "늦은 밤이네요. 쉬엄쉬엄 진행해 보세요",
        }
    }
}

/// Zero-allocation static UI string table across all 5 languages.
pub fn tr(lang: UiLanguage, key: &'static str) -> &'static str {
    match (lang, key) {
        // ---- First-Run Onboarding Setup Sheet ----
        (UiLanguage::En, "setup.title") => "Welcome to XyzCode",
        (UiLanguage::ZhTw, "setup.title") => "歡迎來到 XyzCode",
        (UiLanguage::Ja, "setup.title") => "XyzCode へようこそ",
        (UiLanguage::Ko, "setup.title") => "XyzCode에 오신 것을 환영합니다",
        (_, "setup.title") => "欢迎来到 XyzCode",

        (UiLanguage::En, "setup.sub") => "Pick your language, color palette & focus — takes 3 seconds and can be changed anytime.",
        (UiLanguage::ZhTw, "setup.sub") => "先選擇你習慣的語言、配色與常用場景，3 秒即可開始，後續隨時可在左下角調整。",
        (UiLanguage::Ja, "setup.sub") => "言語・カラーテーマ・作業スタイルを選択してください（後からいつでも変更できます）。",
        (UiLanguage::Ko, "setup.sub") => "언어, 컬러 테마, 주요 작업 모드를 선택하세요. 언제든 좌하단에서 변경할 수 있습니다.",
        (_, "setup.sub") => "先选择习惯的语言、配色与常用场景，3 秒即可轻快起步，后续随时可在左下角切换。",

        (UiLanguage::En, "setup.sec_lang") => "1. Interface Language",
        (UiLanguage::ZhTw, "setup.sec_lang") => "1. 介面語言",
        (UiLanguage::Ja, "setup.sec_lang") => "1. 表示言語",
        (UiLanguage::Ko, "setup.sec_lang") => "1. 인터페이스 언어",
        (_, "setup.sec_lang") => "1. 界面语言",

        (UiLanguage::En, "setup.sec_theme") => "2. Color Palette (Live Preview)",
        (UiLanguage::ZhTw, "setup.sec_theme") => "2. 主題配色（點擊即時預覽）",
        (UiLanguage::Ja, "setup.sec_theme") => "2. カラーテーマ（クリックで即時反映）",
        (UiLanguage::Ko, "setup.sec_theme") => "2. 컬러 테마 (클릭 즉시 미리보기)",
        (_, "setup.sec_theme") => "2. 主题配色（点击实时预览）",

        (UiLanguage::En, "setup.sec_scene") => "3. Starting Focus (27 Professions Supported)",
        (UiLanguage::ZhTw, "setup.sec_scene") => "3. 常用場景（支援 27 種職業自適應）",
        (UiLanguage::Ja, "setup.sec_scene") => "3. よく使う作業シーン（全 27 職種対応）",
        (UiLanguage::Ko, "setup.sec_scene") => "3. 주요 작업 분야 (27개 직군 지원)",
        (_, "setup.sec_scene") => "3. 常用场景（支持 27 种职业自适应）",

        (UiLanguage::En, "setup.start_btn") => "Enter XyzCode →",
        (UiLanguage::ZhTw, "setup.start_btn") => "開始使用 XyzCode →",
        (UiLanguage::Ja, "setup.start_btn") => "XyzCode をはじめる →",
        (UiLanguage::Ko, "setup.start_btn") => "XyzCode 시작하기 →",
        (_, "setup.start_btn") => "开始使用 XyzCode →",

        (UiLanguage::En, "setup.footer_tip") => "Tip: Press Ctrl+P anytime for the global Command Palette.",
        (UiLanguage::ZhTw, "setup.footer_tip") => "提示：隨時按 Ctrl+P 可喚出全域命令面板，在左下角隨時切換語言與配色。",
        (UiLanguage::Ja, "setup.footer_tip") => "ヒント：Ctrl+P でいつでもコマンドパレットを開けます。",
        (UiLanguage::Ko, "setup.footer_tip") => "팁: 언제든 Ctrl+P로 전역 명령 팔레트를 열 수 있습니다.",
        (_, "setup.footer_tip") => "贴士：随时按 Ctrl+P 唤出全局命令面板，左下角可一键切换语言与配色。",

        // ---- Sidebar Pillars ----
        (UiLanguage::En, "nav.workbench") => "Workbench",
        (UiLanguage::ZhTw, "nav.workbench") => "工作台",
        (UiLanguage::Ja, "nav.workbench") => "ワークベンチ",
        (UiLanguage::Ko, "nav.workbench") => "워크벤치",
        (_, "nav.workbench") => "工作台",

        (UiLanguage::En, "nav.chat") => "Chat Studio",
        (UiLanguage::ZhTw, "nav.chat") => "對話工作台",
        (UiLanguage::Ja, "nav.chat") => "チャット",
        (UiLanguage::Ko, "nav.chat") => "대화 스튜디오",
        (_, "nav.chat") => "对话工作台",

        (UiLanguage::En, "nav.cockpit") => "Tasks & Approval",
        (UiLanguage::ZhTw, "nav.cockpit") => "任務與拍板",
        (UiLanguage::Ja, "nav.cockpit") => "タスク・承認",
        (UiLanguage::Ko, "nav.cockpit") => "작업 및 결재",
        (_, "nav.cockpit") => "任务与拍板",

        (UiLanguage::En, "nav.knowledge") => "Knowledge & Roles",
        (UiLanguage::ZhTw, "nav.knowledge") => "知識與範本",
        (UiLanguage::Ja, "nav.knowledge") => "知識・テンプレート",
        (UiLanguage::Ko, "nav.knowledge") => "지식 및 템플릿",
        (_, "nav.knowledge") => "知识与模板",

        (UiLanguage::En, "nav.alerts") => "Alerts & Radar",
        (UiLanguage::ZhTw, "nav.alerts") => "提醒與雷達",
        (UiLanguage::Ja, "nav.alerts") => "通知・レーダー",
        (UiLanguage::Ko, "nav.alerts") => "알림 및 레이더",
        (_, "nav.alerts") => "提醒与雷达",

        (UiLanguage::En, "nav.models") => "Models & Plugins",
        (UiLanguage::ZhTw, "nav.models") => "模型與外掛",
        (UiLanguage::Ja, "nav.models") => "モデル・プラグイン",
        (UiLanguage::Ko, "nav.models") => "모델 및 플러그인",
        (_, "nav.models") => "模型与插件",

        (UiLanguage::En, "nav.workspace") => "Workspace",
        (UiLanguage::ZhTw, "nav.workspace") => "工作區",
        (UiLanguage::Ja, "nav.workspace") => "ワークスペース",
        (UiLanguage::Ko, "nav.workspace") => "워크스페이스",
        (_, "nav.workspace") => "工作区",

        (UiLanguage::En, "nav.branch") => "Branch",
        (UiLanguage::ZhTw, "nav.branch") => "分支",
        (UiLanguage::Ja, "nav.branch") => "ブランチ",
        (UiLanguage::Ko, "nav.branch") => "브랜치",
        (_, "nav.branch") => "分支",

        (UiLanguage::En, "nav.search_hint") => "Search history & memory...",
        (UiLanguage::ZhTw, "nav.search_hint") => "搜尋歷史與記憶...",
        (UiLanguage::Ja, "nav.search_hint") => "履歴と記憶を検索...",
        (UiLanguage::Ko, "nav.search_hint") => "기록 및 메모리 검색...",
        (_, "nav.search_hint") => "搜索历史与记忆...",

        (UiLanguage::En, "nav.setup") => "Setup",
        (UiLanguage::ZhTw, "nav.setup") => "待設定",
        (UiLanguage::Ja, "nav.setup") => "未設定",
        (UiLanguage::Ko, "nav.setup") => "설정 필요",
        (_, "nav.setup") => "待配置",

        (UiLanguage::En, "tab.chat") => "Chat",
        (UiLanguage::ZhTw, "tab.chat") => "對話",
        (UiLanguage::Ja, "tab.chat") => "チャット",
        (UiLanguage::Ko, "tab.chat") => "대화",
        (_, "tab.chat") => "对话",

        (UiLanguage::En, "tab.term") => ">_ Term",
        (UiLanguage::ZhTw, "tab.term") => ">_ 終端",
        (UiLanguage::Ja, "tab.term") => ">_ 端末",
        (UiLanguage::Ko, "tab.term") => ">_ 터미널",
        (_, "tab.term") => ">_ 终端",

        (UiLanguage::En, "tab.tools") => "Tools",
        (UiLanguage::ZhTw, "tab.tools") => "工具",
        (UiLanguage::Ja, "tab.tools") => "ツール",
        (UiLanguage::Ko, "tab.tools") => "도구",
        (_, "tab.tools") => "工具",

        (UiLanguage::En, "tab.split") => "Split",
        (UiLanguage::ZhTw, "tab.split") => "分屏",
        (UiLanguage::Ja, "tab.split") => "分割",
        (UiLanguage::Ko, "tab.split") => "분할",
        (_, "tab.split") => "分屏",

        (UiLanguage::En, "byok.no_key") => "No model API key connected yet · Pick a model below or enter key",
        (UiLanguage::ZhTw, "byok.no_key") => "尚未連接模型 API Key · 可在下方切換模型或快捷填入",
        (UiLanguage::Ja, "byok.no_key") => "モデル API Key 未設定 · 下部から選択またはクイック入力できます",
        (UiLanguage::Ko, "byok.no_key") => "연결된 모델 API Key가 없습니다 · 아래에서 선택하거나 바로 입력하세요",
        (_, "byok.no_key") => "尚未连接模型 API Key · 可在下方切换模型或快捷填入",

        (UiLanguage::En, "byok.quick_key") => "Quick API Key",
        (UiLanguage::ZhTw, "byok.quick_key") => "快捷填入 Key",
        (UiLanguage::Ja, "byok.quick_key") => "API Key 入力",
        (UiLanguage::Ko, "byok.quick_key") => "빠른 Key 입력",
        (_, "byok.quick_key") => "快捷填入 Key",

        (UiLanguage::En, "byok.more_models") => "More Models →",
        (UiLanguage::ZhTw, "byok.more_models") => "更多模型 →",
        (UiLanguage::Ja, "byok.more_models") => "モデル設定 →",
        (UiLanguage::Ko, "byok.more_models") => "모델 더보기 →",
        (_, "byok.more_models") => "更多模型 →",

        // ---- Welcome Hero & Gentle 3-Step Guide ----
        (UiLanguage::En, "hero.sub") => "Type your idea below, or start with a quick action",
        (UiLanguage::ZhTw, "hero.sub") => "直接說出想法，或點下方入口快速起步",
        (UiLanguage::Ja, "hero.sub") => "アイデアを入力するか、下のクイック入口から始めましょう",
        (UiLanguage::Ko, "hero.sub") => "아이디어를 바로 입력하거나 아래 빠른 시작 카드를 눌러보세요",
        (_, "hero.sub") => "直接说出想法，或点下方入口快速起步",

        (UiLanguage::En, "hero.zero_pending") => "All Clear",
        (UiLanguage::ZhTw, "hero.zero_pending") => "零待拍板",
        (UiLanguage::Ja, "hero.zero_pending") => "承認待ちゼロ",
        (UiLanguage::Ko, "hero.zero_pending") => "대기 없음",
        (_, "hero.zero_pending") => "零待拍板",

        (UiLanguage::En, "starter.arch.t") => "◈ Map This Project",
        (UiLanguage::ZhTw, "starter.arch.t") => "◈ 梳理當前專案",
        (UiLanguage::Ja, "starter.arch.t") => "◈ プロジェクト構造を把握",
        (UiLanguage::Ko, "starter.arch.t") => "◈ 프로젝트 구조 파악",
        (_, "starter.arch.t") => "◈ 梳理当前项目",

        (UiLanguage::En, "starter.arch.d") => "Understand architecture, core modules & entrypoints fast",
        (UiLanguage::ZhTw, "starter.arch.d") => "快速讀懂目錄架構、核心模組與程式碼入口",
        (UiLanguage::Ja, "starter.arch.d") => "ディレクトリ構成・主要モジュール・入口を素早く要約",
        (UiLanguage::Ko, "starter.arch.d") => "디렉터리 구조, 핵심 모듈, 진입점을 빠르게 분석",
        (_, "starter.arch.d") => "快速读懂目录架构、核心模块与代码入口",

        (UiLanguage::En, "starter.review.t") => "✦ Review Changes",
        (UiLanguage::ZhTw, "starter.review.t") => "✦ 審閱程式碼改動",
        (UiLanguage::Ja, "starter.review.t") => "✦ コード変更をレビュー",
        (UiLanguage::Ko, "starter.review.t") => "✦ 코드 변경 사항 리뷰",
        (_, "starter.review.t") => "✦ 审阅代码改动",

        (UiLanguage::En, "starter.review.d") => "Zero-token security scan, bug check & behavior impact brief",
        (UiLanguage::ZhTw, "starter.review.d") => "零成本分包檢查安全隱患、缺陷與影響簡報",
        (UiLanguage::Ja, "starter.review.d") => "0トークンで脆弱性・バグ・影響範囲を自動仕分け",
        (UiLanguage::Ko, "starter.review.d") => "0-토큰 보안 점검, 결함 탐지 및 영향 브리핑",
        (_, "starter.review.d") => "零成本分包检查安全隐患、缺陷与影响简报",

        (UiLanguage::En, "starter.intent.t") => "★ Switch Profession",
        (UiLanguage::ZhTw, "starter.intent.t") => "★ 切換職業場景",
        (UiLanguage::Ja, "starter.intent.t") => "★ 職種ワークベンチ切替",
        (UiLanguage::Ko, "starter.intent.t") => "★ 직군 워크벤치 전환",
        (_, "starter.intent.t") => "★ 切换职业场景",

        (UiLanguage::En, "starter.intent.d") => "27 adaptive professions · AI Video, Dev, Legal & more",
        (UiLanguage::ZhTw, "starter.intent.d") => "27 種職業自適應 · 含 AI 影片 / 研發 / 法務",
        (UiLanguage::Ja, "starter.intent.d") => "全 27 職種対応（AI 動画制作・開発・法務など）",
        (UiLanguage::Ko, "starter.intent.d") => "27개 직군 자동 최적화 · AI 영상 / 개발 / 법무",
        (_, "starter.intent.d") => "27 种职业自适应 · 含 AI 视频 / 研发 / 法务",

        (UiLanguage::En, "guide.title") => "Quick Start",
        (UiLanguage::ZhTw, "guide.title") => "新手 3 步引導",
        (UiLanguage::Ja, "guide.title") => "はじめての 3 ステップ",
        (UiLanguage::Ko, "guide.title") => "빠른 시작 3단계",
        (_, "guide.title") => "新手 3 步引导",

        (UiLanguage::En, "guide.step1") => "1. Connect Model / Ollama",
        (UiLanguage::ZhTw, "guide.step1") => "1. 連接模型或本機 CLI",
        (UiLanguage::Ja, "guide.step1") => "1. モデル / Ollama を接続",
        (UiLanguage::Ko, "guide.step1") => "1. 모델 / Ollama 연결",
        (_, "guide.step1") => "1. 连接模型或本机 CLI",

        (UiLanguage::En, "guide.step2") => "2. Pick Scene or Ask",
        (UiLanguage::ZhTw, "guide.step2") => "2. 選職業或發第一問",
        (UiLanguage::Ja, "guide.step2") => "2. 職種選択または初回質問",
        (UiLanguage::Ko, "guide.step2") => "2. 직군 선택 또는 첫 질문",
        (_, "guide.step2") => "2. 选职业或发第一问",

        (UiLanguage::En, "guide.step3") => "3. Try Approval Cockpit",
        (UiLanguage::ZhTw, "guide.step3") => "3. 認識專注拍板台",
        (UiLanguage::Ja, "guide.step3") => "3. 集中承認コックピット",
        (UiLanguage::Ko, "guide.step3") => "3. 집중 결재 콕핏 보기",
        (_, "guide.step3") => "3. 认识专注拍板台",

        // ---- Composer & Controls ----
        (UiLanguage::En, "comp.hint") => "Enter to send · Shift+Enter newline · @ file · # bank · Ctrl+K dispatch",
        (UiLanguage::ZhTw, "comp.hint") => "Enter 發送 · Shift+Enter 換行 · @ 引用檔案 · # 上下文銀行 · Ctrl+K 拆單",
        (UiLanguage::Ja, "comp.hint") => "Enter で送信 · Shift+Enter 改行 · @ ファイル · # バンク · Ctrl+K タスク配車",
        (UiLanguage::Ko, "comp.hint") => "Enter 전송 · Shift+Enter 줄바꿈 · @ 파일 · # 뱅크 · Ctrl+K 작업 배차",
        (_, "comp.hint") => "Enter 发送 · Shift+Enter 换行 · @ 引用文件 · # 上下文银行 · Ctrl+K 拆单",

        (UiLanguage::En, "comp.model") => "Model",
        (UiLanguage::ZhTw, "comp.model") => "選擇模型",
        (UiLanguage::Ja, "comp.model") => "モデル選択",
        (UiLanguage::Ko, "comp.model") => "모델 선택",
        (_, "comp.model") => "选择模型",

        (UiLanguage::En, "comp.think") => "Think",
        (UiLanguage::ZhTw, "comp.think") => "思考",
        (UiLanguage::Ja, "comp.think") => "思考",
        (UiLanguage::Ko, "comp.think") => "사고",
        (_, "comp.think") => "思考",

        (UiLanguage::En, "comp.steward") => "Steward ▾",
        (UiLanguage::ZhTw, "comp.steward") => "管家 ▾",
        (UiLanguage::Ja, "comp.steward") => "執事 ▾",
        (UiLanguage::Ko, "comp.steward") => "집사 ▾",
        (_, "comp.steward") => "管家 ▾",

        (UiLanguage::En, "comp.direct") => "Direct ▾",
        (UiLanguage::ZhTw, "comp.direct") => "直聊 ▾",
        (UiLanguage::Ja, "comp.direct") => "直談 ▾",
        (UiLanguage::Ko, "comp.direct") => "직접 ▾",
        (_, "comp.direct") => "直聊 ▾",

        (UiLanguage::En, "comp.lens") => "✦ Lens ▾",
        (UiLanguage::ZhTw, "comp.lens") => "✦ 思維 ▾",
        (UiLanguage::Ja, "comp.lens") => "✦ 思考法 ▾",
        (UiLanguage::Ko, "comp.lens") => "✦ 사고법 ▾",
        (_, "comp.lens") => "✦ 思维 ▾",

        (UiLanguage::En, "comp.pii") => "PII",
        (UiLanguage::ZhTw, "comp.pii") => "脫敏",
        (UiLanguage::Ja, "comp.pii") => "匿名化",
        (UiLanguage::Ko, "comp.pii") => "비식별",
        (_, "comp.pii") => "脱敏",

        // ---- Cockpit ----
        (UiLanguage::En, "cockpit.title") => "Focus Approval Cockpit",
        (UiLanguage::ZhTw, "cockpit.title") => "專注拍板台",
        (UiLanguage::Ja, "cockpit.title") => "集中承認コックピット",
        (UiLanguage::Ko, "cockpit.title") => "집중 결재 콕핏",
        (_, "cockpit.title") => "专注拍板台",

        (UiLanguage::En, "cockpit.sub") => "Verified L2 deliveries in one place · Inline Worktree Diff · 15s Undo Merge",
        (UiLanguage::ZhTw, "cockpit.sub") => "核心 L2 交付集中拍板放行 · 卡內直覽 Diff · 15 秒撤銷合併安全網",
        (UiLanguage::Ja, "cockpit.sub") => "検証済み L2 カードを一括承認 · インライン差分 · 15秒マージ取消",
        (UiLanguage::Ko, "cockpit.sub") => "검증된 L2 결재 집중 승인 · 인라인 Diff · 15초 병합 실행 취소",
        (_, "cockpit.sub") => "核心 L2 交付集中拍板放行 · 卡内直览 Diff · 15 秒撤销合并安全网",

        _ => key,
    }
}
