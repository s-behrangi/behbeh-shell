pub mod term;

use crate::term::Terminal;

fn main() {
    let mut terminal = Terminal::default();
    terminal.repl();
}