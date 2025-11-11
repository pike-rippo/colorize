use std::fmt;

/// ANSIカラーと装飾を表す列挙型
#[derive(Clone, Copy)]
pub enum Color {
    Reset,

    // 通常の文字色
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    // 明るい文字色
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,

    // 通常の背景色
    BgBlack,
    BgRed,
    BgGreen,
    BgYellow,
    BgBlue,
    BgMagenta,
    BgCyan,
    BgWhite,
    // 明るい背景色
    BrightBgBlack,
    BrightBgRed,
    BrightBgGreen,
    BrightBgYellow,
    BrightBgBlue,
    BrightBgMagenta,
    BrightBgCyan,
    BrightBgWhite,

    // 修飾
    Bold,
    Italic,
    Underline,
    Strikethrough,
    DoubleUnderline,
}

impl Color {
    /// 対応するANSIエスケープコードを返す
    pub fn code(&self) -> &'static str {
        match self {
            // 通常の文字色
            Color::Black => "\x1b[30m",
            Color::Red => "\x1b[31m",
            Color::Green => "\x1b[32m",
            Color::Yellow => "\x1b[33m",
            Color::Blue => "\x1b[34m",
            Color::Magenta => "\x1b[35m",
            Color::Cyan => "\x1b[36m",
            Color::White => "\x1b[37m",

            // 明るい文字色
            Color::BrightBlack => "\x1b[90m",
            Color::BrightRed => "\x1b[91m",
            Color::BrightGreen => "\x1b[92m",
            Color::BrightYellow => "\x1b[93m",
            Color::BrightBlue => "\x1b[94m",
            Color::BrightMagenta => "\x1b[95m",
            Color::BrightCyan => "\x1b[96m",
            Color::BrightWhite => "\x1b[97m",

            // 背景色
            Color::BgBlack => "\x1b[40m",
            Color::BgRed => "\x1b[41m",
            Color::BgGreen => "\x1b[42m",
            Color::BgYellow => "\x1b[43m",
            Color::BgBlue => "\x1b[44m",
            Color::BgMagenta => "\x1b[45m",
            Color::BgCyan => "\x1b[46m",
            Color::BgWhite => "\x1b[47m",

            // 明るい背景色
            Color::BrightBgBlack => "\x1b[100m",
            Color::BrightBgRed => "\x1b[101m",
            Color::BrightBgGreen => "\x1b[102m",
            Color::BrightBgYellow => "\x1b[103m",
            Color::BrightBgBlue => "\x1b[104m",
            Color::BrightBgMagenta => "\x1b[105m",
            Color::BrightBgCyan => "\x1b[106m",
            Color::BrightBgWhite => "\x1b[107m",

            // 装飾
            Color::Bold => "\x1b[1m",
            Color::Italic => "\x1b[3m",
            Color::Underline => "\x1b[4m",
            Color::Strikethrough => "\x1b[9m",
            Color::DoubleUnderline => "\x1b[21m",

            // リセット
            Color::Reset => "\x1b[0m",
        }
    }

    /// テキストを色付きでラップ
    pub fn wrap(&self, text: &str) -> String {
        format!("{}{}{}", self.code(), text, Color::Reset.code())
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.code())
    }
}
