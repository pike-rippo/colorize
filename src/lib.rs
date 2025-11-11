mod color;
mod colorize;

pub use color::Color;
pub use colorize::Colorize;

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn color_test() {
        println!("{}Error{}: something went wrong", Color::Red, Color::Reset);

        println!(
            "{}",
            "test"
                .red()
                .on_bright_blue()
                .bold()
                .double_underline()
                .italic()
                .strikethrough()
        );

        println!("{}", "Running".bright_green().bold());

        println!("{}", Color::Blue.wrap("Information"));
    }
}
