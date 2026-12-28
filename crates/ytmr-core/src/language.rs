//! Languages of the app and every text that is not written in a `.slint` file.
//! The texts of those are in `crates/ytmr-ui/lang`.

use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

/// The name of the app, the same in every language.
pub const APP_NAME: &str = "YM Wrap";

/// Serialized as the code that also names the folder with the UI's texts and
/// that YouTube Music understands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Vi,
    Ja,
    Ko,
    Es,
}

static CURRENT: AtomicU8 = AtomicU8::new(Language::En as u8);

impl Language {
    /// In the order they are offered.
    pub const ALL: [Self; 5] = [Self::En, Self::Vi, Self::Ja, Self::Ko, Self::Es];

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Vi => "vi",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::Es => "es",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.code() == code)
    }

    /// What its speakers call it.
    pub fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Vi => "Tiếng Việt",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
            Self::Es => "Español",
        }
    }

    #[cfg(windows)]
    /// The language Windows is shown in, or English if we do not have it.
    pub fn system() -> Self {
        Self::from_windows(GetUserDefaultUILanguage())
    }

    #[cfg(target_os = "linux")]
    pub fn system() -> Self {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .filter_map(|k| std::env::var(k).ok())
            .find(|v| !v.is_empty())
            .and_then(|v| Self::from_code(v.split(['_', '.', '-', '@']).next()?))
            .unwrap_or(Self::En)
    }

    #[cfg(windows)]
    fn from_windows(id: u16) -> Self {
        // The other bits tell the region.
        match id & 0x3ff {
            0x2a => Self::Vi,
            0x11 => Self::Ja,
            0x12 => Self::Ko,
            0x0a => Self::Es,
            _ => Self::En,
        }
    }

    /// Makes this the language of [`texts`] in the whole process.
    pub fn activate(self) {
        CURRENT.store(self as u8, Ordering::Relaxed);
    }

    pub fn texts(self) -> &'static Texts {
        match self {
            Self::En => &EN,
            Self::Vi => &VI,
            Self::Ja => &JA,
            Self::Ko => &KO,
            Self::Es => &ES,
        }
    }
}

pub fn current() -> Language {
    let current = CURRENT.load(Ordering::Relaxed);
    Language::ALL
        .into_iter()
        .find(|l| *l as u8 == current)
        .unwrap_or(Language::En)
}

/// The texts in the language that is in use.
pub fn texts() -> &'static Texts {
    current().texts()
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    safe fn GetUserDefaultUILanguage() -> u16;
}

/// `{}` stands for what the text is about.
pub struct Texts {
    // Tray menu and Widgets board
    pub open_app: &'static str,
    pub play: &'static str,
    pub pause: &'static str,
    pub next: &'static str,
    pub previous: &'static str,
    pub toggle_widget: &'static str,
    pub open_page: &'static str,
    pub quit: &'static str,
    pub nothing_playing: &'static str,
    pub ad: &'static str,
    pub cover_of: &'static str,

    // Errors of the host
    pub already_open: &'static str,
    pub no_such_style: &'static str,
    pub style_needs_name: &'static str,
    pub no_such_theme: &'static str,
    pub theme_needs_name: &'static str,
    pub no_such_widget: &'static str,
    pub widget_needs_name: &'static str,
    pub page_restarted: &'static str,
    pub page_silent: &'static str,
    pub page_not_loaded: &'static str,

    // Errors of the page, see `page_error`
    pub nothing_to_play: &'static str,
    pub not_in_queue: &'static str,
    pub cannot_play: &'static str,
    pub cannot_remove_current: &'static str,
    pub http_error: &'static str,

    // Main window
    pub connection_lost: &'static str,
    pub style_saved: &'static str,
    pub theme_saved: &'static str,
    pub widget_saved: &'static str,
    pub bad_picture: &'static str,
    pub loading_lyrics: &'static str,
    pub no_lyrics: &'static str,
    pub type_to_search: &'static str,
    pub no_results: &'static str,
    pub sign_in_for_library: &'static str,
    pub empty_section: &'static str,
    pub empty_page: &'static str,
    pub will_play_next: &'static str,
    pub added_to_queue: &'static str,
    pub added_to: &'static str,
    pub removed_from_playlist: &'static str,
    pub sleeps_in: &'static str,
    pub restore_style: &'static str,
    pub delete_style: &'static str,

    // Looks of the player, and names of the bundled themes, playstyles and styles
    // of the widget
    pub cover: &'static str,
    pub vinyl: &'static str,
    pub cassette: &'static str,
    pub minimal: &'static str,
    pub lyrics: &'static str,
    pub default_style: &'static str,
    pub neon: &'static str,
    pub night: &'static str,
    pub waves: &'static str,
    pub aurora: &'static str,
    pub halo: &'static str,
    pub warm: &'static str,
    pub old_tape: &'static str,
    pub heavy_bass: &'static str,
    pub vocals: &'static str,
    pub late_night: &'static str,
    pub compact: &'static str,
    pub card: &'static str,
    /// Not the same as `cover`, which is a theme.
    pub large_cover: &'static str,
    pub cover_backdrop: &'static str,
    /// The widget as it looked before it had styles.
    pub mine: &'static str,
}

impl Texts {
    /// The page reports known problems as `code` or `code:detail`; see
    /// `bridge.js`. Anything else comes from the browser and stays as it is.
    pub fn page_error(&self, error: &str) -> String {
        let (code, detail) = error.split_once(':').unwrap_or((error, ""));
        match code {
            "nothing-to-play" => self.nothing_to_play.into(),
            "not-in-queue" => self.not_in_queue.into(),
            "cannot-play" => self.cannot_play.into(),
            "cannot-remove-current" => self.cannot_remove_current.into(),
            "http" => fill(self.http_error, detail),
            _ => error.into(),
        }
    }
}

/// Puts `value` in the place of `{}`.
pub fn fill(text: &str, value: &str) -> String {
    text.replacen("{}", value, 1)
}

const EN: Texts = Texts {
    open_app: "Open YM Wrap",
    play: "Play",
    pause: "Pause",
    next: "Next",
    previous: "Previous",
    toggle_widget: "Show/hide floating widget",
    open_page: "Open the YouTube Music page (sign in)",
    quit: "Quit completely",
    nothing_playing: "Nothing playing yet",
    ad: "Advertisement",
    cover_of: "Cover of {}",

    already_open: "This window is already open",
    no_such_style: "Playstyle not found",
    style_needs_name: "Give the playstyle a name",
    no_such_theme: "Theme not found",
    theme_needs_name: "Give the theme a name",
    no_such_widget: "Widget style not found",
    widget_needs_name: "Give the widget style a name",
    page_restarted: "YouTube Music just restarted, please try again",
    page_silent: "YouTube Music is not responding",
    page_not_loaded: "YouTube Music is not loaded yet",

    nothing_to_play: "There is nothing to play yet",
    not_in_queue: "This song is no longer in the queue",
    cannot_play: "This song cannot be played",
    cannot_remove_current: "The song that is playing cannot be removed",
    http_error: "YouTube Music reported HTTP error {}",

    connection_lost: "Lost the connection to the background player",
    style_saved: "Playstyle saved",
    theme_saved: "Theme saved",
    widget_saved: "Widget style saved",
    bad_picture: "This picture cannot be opened",
    loading_lyrics: "Loading lyrics…",
    no_lyrics: "No lyrics for this song yet.",
    type_to_search: "Type something and press Enter.",
    no_results: "No results found.",
    sign_in_for_library: "Sign in to see your library.",
    empty_section: "Nothing here yet.",
    empty_page: "No content.",
    will_play_next: "Will play next",
    added_to_queue: "Added to the queue",
    added_to: "Added to {}",
    removed_from_playlist: "Removed from the playlist",
    sleeps_in: "Stops in {}",
    restore_style: "Restore original",
    delete_style: "Delete",

    cover: "Big cover",
    vinyl: "Vinyl",
    cassette: "Cassette",
    minimal: "Minimal",
    lyrics: "Lyrics",
    default_style: "Default",
    neon: "Neon",
    night: "Night",
    waves: "Waves",
    aurora: "Aurora",
    halo: "Halo",
    warm: "Warm",
    old_tape: "Old tape",
    heavy_bass: "Heavy bass",
    vocals: "Vocals",
    late_night: "Late night",
    compact: "Compact bar",
    card: "Card",
    large_cover: "Large cover",
    cover_backdrop: "Cover backdrop",
    mine: "My widget",
};

const VI: Texts = Texts {
    open_app: "Mở YM Wrap",
    play: "Phát",
    pause: "Tạm dừng",
    next: "Bài tiếp",
    previous: "Bài trước",
    toggle_widget: "Bật/tắt widget nổi",
    open_page: "Mở trang YouTube Music (đăng nhập)",
    quit: "Thoát hoàn toàn",
    nothing_playing: "Chưa phát bài nào",
    ad: "Quảng cáo",
    cover_of: "Bìa của {}",

    already_open: "Cửa sổ này đang mở",
    no_such_style: "Không tìm thấy playstyle",
    style_needs_name: "Hãy đặt tên cho playstyle",
    no_such_theme: "Không tìm thấy giao diện",
    theme_needs_name: "Hãy đặt tên cho giao diện",
    no_such_widget: "Không tìm thấy kiểu widget",
    widget_needs_name: "Hãy đặt tên cho kiểu widget",
    page_restarted: "YouTube Music vừa khởi động lại, hãy thử lại",
    page_silent: "YouTube Music không trả lời",
    page_not_loaded: "Chưa tải YouTube Music",

    nothing_to_play: "Chưa có bài nào để phát",
    not_in_queue: "Bài này không còn trong hàng đợi",
    cannot_play: "Không phát được bài này",
    cannot_remove_current: "Không thể bỏ bài đang phát",
    http_error: "YouTube Music báo lỗi HTTP {}",

    connection_lost: "Mất kết nối với trình phát nền",
    style_saved: "Đã lưu playstyle",
    theme_saved: "Đã lưu giao diện",
    widget_saved: "Đã lưu kiểu widget",
    bad_picture: "Không mở được ảnh này",
    loading_lyrics: "Đang tải lời…",
    no_lyrics: "Bài này chưa có lời.",
    type_to_search: "Nhập từ khóa rồi nhấn Enter.",
    no_results: "Không tìm thấy kết quả nào.",
    sign_in_for_library: "Đăng nhập để xem thư viện của bạn.",
    empty_section: "Mục này chưa có gì.",
    empty_page: "Không có nội dung.",
    will_play_next: "Sẽ phát tiếp theo",
    added_to_queue: "Đã thêm vào hàng đợi",
    added_to: "Đã thêm vào {}",
    removed_from_playlist: "Đã xóa khỏi playlist",
    sleeps_in: "Tắt sau {}",
    restore_style: "Khôi phục gốc",
    delete_style: "Xóa",

    cover: "Bìa lớn",
    vinyl: "Đĩa than",
    cassette: "Cassette",
    minimal: "Tối giản",
    lyrics: "Lời bài hát",
    default_style: "Mặc định",
    neon: "Neon",
    night: "Đêm",
    waves: "Sóng",
    aurora: "Cực quang",
    halo: "Hào quang",
    warm: "Ấm",
    old_tape: "Băng cũ",
    heavy_bass: "Bass mạnh",
    vocals: "Giọng hát",
    late_night: "Đêm khuya",
    compact: "Thanh gọn",
    card: "Thẻ",
    large_cover: "Bìa lớn",
    cover_backdrop: "Nền bìa",
    mine: "Của tôi",
};

const JA: Texts = Texts {
    open_app: "YM Wrap を開く",
    play: "再生",
    pause: "一時停止",
    next: "次の曲",
    previous: "前の曲",
    toggle_widget: "ミニウィジェットの表示/非表示",
    open_page: "YouTube Music のページを開く（ログイン）",
    quit: "完全に終了",
    nothing_playing: "曲を再生していません",
    ad: "広告",
    cover_of: "「{}」のジャケット",

    already_open: "このウィンドウはすでに開いています",
    no_such_style: "プレイスタイルが見つかりません",
    style_needs_name: "プレイスタイルに名前を付けてください",
    no_such_theme: "テーマが見つかりません",
    theme_needs_name: "テーマに名前を付けてください",
    no_such_widget: "ウィジェットのスタイルが見つかりません",
    widget_needs_name: "ウィジェットのスタイルに名前を付けてください",
    page_restarted: "YouTube Music が再起動しました。もう一度お試しください",
    page_silent: "YouTube Music が応答しません",
    page_not_loaded: "YouTube Music がまだ読み込まれていません",

    nothing_to_play: "再生できる曲がまだありません",
    not_in_queue: "この曲はもうキューにありません",
    cannot_play: "この曲は再生できません",
    cannot_remove_current: "再生中の曲は削除できません",
    http_error: "YouTube Music が HTTP エラー {} を返しました",

    connection_lost: "バックグラウンドプレーヤーとの接続が切れました",
    style_saved: "プレイスタイルを保存しました",
    theme_saved: "テーマを保存しました",
    widget_saved: "ウィジェットのスタイルを保存しました",
    bad_picture: "この画像を開けません",
    loading_lyrics: "歌詞を読み込み中…",
    no_lyrics: "この曲の歌詞はまだありません。",
    type_to_search: "キーワードを入力して Enter を押してください。",
    no_results: "結果が見つかりませんでした。",
    sign_in_for_library: "ログインするとライブラリが表示されます。",
    empty_section: "まだ何もありません。",
    empty_page: "コンテンツがありません。",
    will_play_next: "次に再生します",
    added_to_queue: "キューに追加しました",
    added_to: "「{}」に追加しました",
    removed_from_playlist: "プレイリストから削除しました",
    sleeps_in: "停止まで {}",
    restore_style: "元に戻す",
    delete_style: "削除",

    cover: "大きなジャケット",
    vinyl: "レコード",
    cassette: "カセット",
    minimal: "ミニマル",
    lyrics: "歌詞",
    default_style: "デフォルト",
    neon: "ネオン",
    night: "夜",
    waves: "波",
    aurora: "オーロラ",
    halo: "後光",
    warm: "あたたかい音",
    old_tape: "古いテープ",
    heavy_bass: "重低音",
    vocals: "ボーカル",
    late_night: "深夜",
    compact: "コンパクト",
    card: "カード",
    large_cover: "ジャケット大",
    cover_backdrop: "ジャケット背景",
    mine: "マイウィジェット",
};

const KO: Texts = Texts {
    open_app: "YM Wrap 열기",
    play: "재생",
    pause: "일시중지",
    next: "다음 곡",
    previous: "이전 곡",
    toggle_widget: "플로팅 위젯 켜기/끄기",
    open_page: "YouTube Music 페이지 열기(로그인)",
    quit: "완전히 종료",
    nothing_playing: "재생 중인 곡이 없습니다",
    ad: "광고",
    cover_of: "{} 커버",

    already_open: "이 창은 이미 열려 있습니다",
    no_such_style: "플레이스타일을 찾을 수 없습니다",
    style_needs_name: "플레이스타일 이름을 입력하세요",
    no_such_theme: "테마를 찾을 수 없습니다",
    theme_needs_name: "테마 이름을 입력하세요",
    no_such_widget: "위젯 스타일을 찾을 수 없습니다",
    widget_needs_name: "위젯 스타일 이름을 입력하세요",
    page_restarted: "YouTube Music이 다시 시작되었습니다. 다시 시도하세요",
    page_silent: "YouTube Music이 응답하지 않습니다",
    page_not_loaded: "YouTube Music이 아직 로드되지 않았습니다",

    nothing_to_play: "아직 재생할 곡이 없습니다",
    not_in_queue: "이 곡은 더 이상 대기열에 없습니다",
    cannot_play: "이 곡을 재생할 수 없습니다",
    cannot_remove_current: "재생 중인 곡은 삭제할 수 없습니다",
    http_error: "YouTube Music에서 HTTP 오류 {}이(가) 발생했습니다",

    connection_lost: "백그라운드 플레이어와의 연결이 끊어졌습니다",
    style_saved: "플레이스타일을 저장했습니다",
    theme_saved: "테마를 저장했습니다",
    widget_saved: "위젯 스타일을 저장했습니다",
    bad_picture: "이 이미지를 열 수 없습니다",
    loading_lyrics: "가사 불러오는 중…",
    no_lyrics: "이 곡은 아직 가사가 없습니다.",
    type_to_search: "검색어를 입력하고 Enter 키를 누르세요.",
    no_results: "검색 결과가 없습니다.",
    sign_in_for_library: "로그인하면 보관함을 볼 수 있습니다.",
    empty_section: "아직 아무것도 없습니다.",
    empty_page: "콘텐츠가 없습니다.",
    will_play_next: "다음에 재생됩니다",
    added_to_queue: "대기열에 추가했습니다",
    added_to: "{}에 추가했습니다",
    removed_from_playlist: "재생목록에서 삭제했습니다",
    sleeps_in: "{} 후 꺼짐",
    restore_style: "원래대로 복원",
    delete_style: "삭제",

    cover: "큰 커버",
    vinyl: "LP판",
    cassette: "카세트",
    minimal: "미니멀",
    lyrics: "가사",
    default_style: "기본",
    neon: "네온",
    night: "밤",
    waves: "물결",
    aurora: "오로라",
    halo: "후광",
    warm: "따뜻한 소리",
    old_tape: "오래된 테이프",
    heavy_bass: "강한 저음",
    vocals: "보컬",
    late_night: "늦은 밤",
    compact: "간단한 바",
    card: "카드",
    large_cover: "대형 커버",
    cover_backdrop: "커버 배경",
    mine: "내 위젯",
};

const ES: Texts = Texts {
    open_app: "Abrir YM Wrap",
    play: "Reproducir",
    pause: "Pausar",
    next: "Siguiente",
    previous: "Anterior",
    toggle_widget: "Mostrar/ocultar widget flotante",
    open_page: "Abrir la página de YouTube Music (iniciar sesión)",
    quit: "Salir por completo",
    nothing_playing: "Sin reproducción",
    ad: "Anuncio",
    cover_of: "Portada de {}",

    already_open: "Esta ventana ya está abierta",
    no_such_style: "No se encontró el estilo",
    style_needs_name: "Ponle un nombre al estilo",
    no_such_theme: "No se encontró el tema",
    theme_needs_name: "Ponle un nombre al tema",
    no_such_widget: "No se encontró el estilo del widget",
    widget_needs_name: "Ponle un nombre al estilo del widget",
    page_restarted: "YouTube Music se ha reiniciado, inténtalo de nuevo",
    page_silent: "YouTube Music no responde",
    page_not_loaded: "YouTube Music aún no se ha cargado",

    nothing_to_play: "Aún no hay nada que reproducir",
    not_in_queue: "Esta canción ya no está en la cola",
    cannot_play: "No se puede reproducir esta canción",
    cannot_remove_current: "No se puede quitar la canción que está sonando",
    http_error: "YouTube Music devolvió el error HTTP {}",

    connection_lost: "Se perdió la conexión con el reproductor en segundo plano",
    style_saved: "Estilo guardado",
    theme_saved: "Tema guardado",
    widget_saved: "Estilo del widget guardado",
    bad_picture: "No se puede abrir esta imagen",
    loading_lyrics: "Cargando la letra…",
    no_lyrics: "Esta canción aún no tiene letra.",
    type_to_search: "Escribe algo y pulsa Intro.",
    no_results: "No se encontraron resultados.",
    sign_in_for_library: "Inicia sesión para ver tu biblioteca.",
    empty_section: "Aún no hay nada aquí.",
    empty_page: "No hay contenido.",
    will_play_next: "Se reproducirá a continuación",
    added_to_queue: "Añadida a la cola",
    added_to: "Añadida a {}",
    removed_from_playlist: "Quitada de la playlist",
    sleeps_in: "Se detiene en {}",
    restore_style: "Restaurar original",
    delete_style: "Eliminar",

    cover: "Portada grande",
    vinyl: "Vinilo",
    cassette: "Casete",
    minimal: "Minimalista",
    lyrics: "Letra",
    default_style: "Predeterminado",
    neon: "Neón",
    night: "Noche",
    waves: "Olas",
    aurora: "Aurora",
    halo: "Halo",
    warm: "Cálido",
    old_tape: "Cinta vieja",
    heavy_bass: "Graves potentes",
    vocals: "Voces",
    late_night: "Madrugada",
    compact: "Barra compacta",
    card: "Tarjeta",
    large_cover: "Portada enorme",
    cover_backdrop: "Portada de fondo",
    mine: "Mi widget",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_lead_back_and_match_the_serialized_form() {
        for language in Language::ALL {
            assert_eq!(Language::from_code(language.code()), Some(language));
            let json = serde_json::to_string(&language).unwrap();
            assert_eq!(json, format!("\"{}\"", language.code()));
        }
        assert_eq!(Language::from_code("fr"), None);
        assert_eq!(Language::from_code(""), None);
    }

    #[test]
    #[cfg(windows)]
    fn languages_of_windows() {
        for (id, language) in [
            (0x0409, Language::En),
            (0x042a, Language::Vi),
            (0x0411, Language::Ja),
            (0x0412, Language::Ko),
            (0x0c0a, Language::Es),
            (0x080a, Language::Es),
            (0x040c, Language::En),
        ] {
            assert_eq!(Language::from_windows(id), language, "{id:x}");
        }
    }

    #[test]
    fn texts_keep_their_placeholder() {
        for language in Language::ALL {
            let t = language.texts();
            for text in [t.cover_of, t.http_error, t.added_to, t.sleeps_in] {
                assert_eq!(text.matches("{}").count(), 1, "{text}");
            }
        }
    }

    #[test]
    fn errors_of_the_page() {
        assert_eq!(
            EN.page_error("http:403"),
            "YouTube Music reported HTTP error 403"
        );
        assert_eq!(EN.page_error("TypeError: x"), "TypeError: x");
        // Every code the page uses has to be known here.
        let bridge = include_str!("../../ytmr-host/js/bridge.js");
        let codes: Vec<_> = bridge
            .split("fail('")
            .skip(1)
            .map(|rest| rest.split_once('\'').unwrap().0)
            .collect();
        assert!(!codes.is_empty());
        for code in codes {
            assert_ne!(EN.page_error(code), code);
        }
    }
}
