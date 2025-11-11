use std::fmt::Display;

use crate::color::Color;

/// 文字列を色付きで扱えるようにするトレイト
pub trait Colorize {
    // 通常の文字色
    fn black(&self) -> String;
    fn red(&self) -> String;
    fn green(&self) -> String;
    fn yellow(&self) -> String;
    fn blue(&self) -> String;
    fn magenta(&self) -> String;
    fn cyan(&self) -> String;
    fn white(&self) -> String;

    // 明るい文字色
    fn bright_black(&self) -> String;
    fn bright_red(&self) -> String;
    fn bright_green(&self) -> String;
    fn bright_yellow(&self) -> String;
    fn bright_blue(&self) -> String;
    fn bright_magenta(&self) -> String;
    fn bright_cyan(&self) -> String;
    fn bright_white(&self) -> String;

    // 背景色
    fn on_black(&self) -> String;
    fn on_red(&self) -> String;
    fn on_green(&self) -> String;
    fn on_yellow(&self) -> String;
    fn on_blue(&self) -> String;
    fn on_magenta(&self) -> String;
    fn on_cyan(&self) -> String;
    fn on_white(&self) -> String;

    // 明るい背景色
    fn on_bright_black(&self) -> String;
    fn on_bright_red(&self) -> String;
    fn on_bright_green(&self) -> String;
    fn on_bright_yellow(&self) -> String;
    fn on_bright_blue(&self) -> String;
    fn on_bright_magenta(&self) -> String;
    fn on_bright_cyan(&self) -> String;
    fn on_bright_white(&self) -> String;

    // 装飾
    fn bold(&self) -> String;
    fn italic(&self) -> String;
    fn underline(&self) -> String;
    fn strikethrough(&self) -> String;
    fn double_underline(&self) -> String;
}

fn f<T: Display>(c: Color, s: T) -> String {
    format!("{}{}{}", c.code(), s, Color::Reset.code())
}

impl<T: Display> Colorize for T {
    fn black(&self) -> String {
        f(Color::Black, self)
    }
    fn red(&self) -> String {
        f(Color::Red, self)
    }
    fn green(&self) -> String {
        f(Color::Green, self)
    }
    fn yellow(&self) -> String {
        f(Color::Yellow, self)
    }
    fn blue(&self) -> String {
        f(Color::Blue, self)
    }
    fn magenta(&self) -> String {
        f(Color::Magenta, self)
    }
    fn cyan(&self) -> String {
        f(Color::Cyan, self)
    }
    fn white(&self) -> String {
        f(Color::White, self)
    }

    fn bright_black(&self) -> String {
        f(Color::BrightBlack, self)
    }
    fn bright_red(&self) -> String {
        f(Color::BrightRed, self)
    }
    fn bright_green(&self) -> String {
        f(Color::BrightGreen, self)
    }
    fn bright_yellow(&self) -> String {
        f(Color::BrightYellow, self)
    }
    fn bright_blue(&self) -> String {
        f(Color::BrightBlue, self)
    }
    fn bright_magenta(&self) -> String {
        f(Color::BrightMagenta, self)
    }
    fn bright_cyan(&self) -> String {
        f(Color::BrightCyan, self)
    }
    fn bright_white(&self) -> String {
        f(Color::BrightWhite, self)
    }

    fn on_black(&self) -> String {
        f(Color::BgBlack, self)
    }
    fn on_red(&self) -> String {
        f(Color::BgRed, self)
    }
    fn on_green(&self) -> String {
        f(Color::BgGreen, self)
    }
    fn on_yellow(&self) -> String {
        f(Color::BgYellow, self)
    }
    fn on_blue(&self) -> String {
        f(Color::BgBlue, self)
    }
    fn on_magenta(&self) -> String {
        f(Color::BgMagenta, self)
    }
    fn on_cyan(&self) -> String {
        f(Color::BgCyan, self)
    }
    fn on_white(&self) -> String {
        f(Color::BgWhite, self)
    }

    fn on_bright_black(&self) -> String {
        f(Color::BrightBgBlack, self)
    }
    fn on_bright_red(&self) -> String {
        f(Color::BrightBgRed, self)
    }
    fn on_bright_green(&self) -> String {
        f(Color::BrightBgGreen, self)
    }
    fn on_bright_yellow(&self) -> String {
        f(Color::BrightBgYellow, self)
    }
    fn on_bright_blue(&self) -> String {
        f(Color::BrightBgBlue, self)
    }
    fn on_bright_magenta(&self) -> String {
        f(Color::BrightBgMagenta, self)
    }
    fn on_bright_cyan(&self) -> String {
        f(Color::BrightBgCyan, self)
    }
    fn on_bright_white(&self) -> String {
        f(Color::BrightBgWhite, self)
    }

    fn bold(&self) -> String {
        f(Color::Bold, self)
    }
    fn italic(&self) -> String {
        f(Color::Italic, self)
    }
    fn underline(&self) -> String {
        f(Color::Underline, self)
    }
    fn strikethrough(&self) -> String {
        f(Color::Strikethrough, self)
    }
    fn double_underline(&self) -> String {
        f(Color::DoubleUnderline, self)
    }
}
