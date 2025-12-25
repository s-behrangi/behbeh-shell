use crossterm::event::{KeyEventKind, KeyEventState, KeyModifiers, Event, KeyCode, KeyEvent};
use std::{env, fs::{File, OpenOptions}};
use is_executable::IsExecutable;

pub enum KeyClass {
    Enter,
    Tab,
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Term,
    Chr(char),
    None
}

#[must_use]
pub fn parse_line(input: &str) -> Vec<String> {
    let mut cargs: Vec<String> = Vec::new();
    let mut next: String = String::new();
    let mut escaped: bool = false;
    let mut in_double_quotes: bool = false;
    let mut in_single_quotes: bool = false;

    for c in input.to_string().chars() {
        match c {
            '"' => {
                if in_double_quotes{
                    if escaped{
                        next.push(c);
                        escaped = false;
                    } else {
                        in_double_quotes = false;
                    }
                } else if in_single_quotes{
                    next.push(c);
                } else if escaped {
                    next.push(c);
                    escaped = false;
                } else {
                    in_double_quotes = true;
                }
                
            },
            '\'' => {
                if in_single_quotes{
                    in_single_quotes = false;
                } else if in_double_quotes{
                    if escaped {
                        next.push('\\');
                        escaped = false;
                    }
                    next.push(c);
                } else if escaped {
                    next.push(c);
                    escaped = false;
                } else{
                    in_single_quotes = true;
                }

            },
            ' ' => {
                if !in_single_quotes && !in_double_quotes {
                    if escaped {
                        next.push(c);
                        escaped = false;
                    } else if ! next.is_empty(){
                        cargs.push(next.clone());
                        next = String::new();
                    }
                } else {
                    if escaped {
                        next.push('\\');
                        escaped = false;
                    }
                    next.push(c);
                }

            },
            '\\' => {
                if in_single_quotes {
                    next.push(c);
                } else if escaped {
                    next.push(c);
                    escaped = false;
                } else {
                    escaped = true;
                }
            },
            _ => {
                if in_double_quotes && escaped{
                    next.push('\\');
                }

                if escaped {
                    escaped = false;
                }
                
                next.push(c);
            }
        }
    }

    if ! next.is_empty() {
        cargs.push(next);
    }

    cargs
}

#[must_use]
pub fn parse_command_pipeline(input: Vec<String>) -> Vec<Vec<String>> {
    let mut cmds: Vec<Vec<String>> = Vec::new();
    let mut next: Vec<String> = Vec::new();

    for arg in &input {
        if arg == &"|".to_string() && ! next.is_empty(){
            cmds.push(next);
            next = Vec::new();
        } else {
            next.push(arg.clone());
        }
    }

    if ! next.is_empty() {
        cmds.push(next);
    }

    cmds
}

pub fn extract_file(args: &mut Vec<String>, specifier: &str) -> Option<String> {
    if let Some(index) = args.iter().position(|x| x == specifier){
        if let Some(path) = args.get(index + 1){
            let result = path.clone();
            args.remove(index);
            args.remove(index);
            return Some(result);
        }
    }
    None
}

pub fn extract_stdout_files(args: &mut Vec<String>) -> Option<File> {
    let stdout_path_one = extract_file(args, ">");
    let stdout_path_two = extract_file(args, "1>");
    let stdout_append_one = extract_file(args, ">>");
    let stdout_append_two = extract_file(args, "1>>");

    if let Some(path) = stdout_path_one {
            return Some(OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(path)
                .expect("failed to open stdout log"));
    } else if let Some(path) = stdout_path_two {
        return Some(OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(path)
                .expect("failed to open stdout log"));
    } else if let Some(path) = stdout_append_one {
        return Some(OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .expect("failed to open stdout log"));

    } else if let Some(path) = stdout_append_two {
        return Some(OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .expect("failed to open stdout log"));
    }
    None
}

pub fn extract_stderr_files(args: &mut Vec<String>) -> Option<File> {
    let stderr_path = extract_file(args, "2>");
    let stderr_append = extract_file(args, "2>>");

    if let Some(path) = stderr_path {
            return Some(OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(path)
                .expect("failed to open stdout log"));
    } else if let Some(path) = stderr_append {
        return Some(OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .expect("failed to open stdout log"));
    }
    None
}

pub fn is_executable_command(input: &str) -> Option<String> {
    let mut exe = String::from(input);
    if cfg!(target_os = "windows") {
        exe += ".exe";
    }
    if let Some(paths) = env::var_os("PATH"){
        for path in env::split_paths(&paths){
            let file_to_check = path.join(&exe); 
            if file_to_check.exists() && file_to_check.is_executable(){
                return Some(file_to_check.to_str().unwrap_or("???").to_string());
            }
        }
    }
    None
}

pub fn get_keyclass(event: &Event) -> KeyClass {
    match event {
        Event::Key(KeyEvent {
                code: KeyCode::Enter,
                modifiers: KeyModifiers::NONE,
                kind: KeyEventKind::Press,
                state: KeyEventState::NONE,} | 
                KeyEvent {
                code: KeyCode::Char('j'),
                modifiers: KeyModifiers::CONTROL,
                kind: KeyEventKind::Press,
                state: KeyEventState::NONE,}) => KeyClass::Enter,
        Event::Key(KeyEvent {
                code: KeyCode::Tab,
                modifiers: KeyModifiers::NONE,
                kind: KeyEventKind::Press,
                state: KeyEventState::NONE,}) => KeyClass::Tab,
        Event::Key(KeyEvent {
                code: KeyCode::Backspace,
                modifiers: KeyModifiers::NONE,
                kind: KeyEventKind::Press,
                state: KeyEventState::NONE,}) => KeyClass::Backspace,
        Event::Key(KeyEvent {
                code: KeyCode::Delete,
                modifiers: KeyModifiers::NONE,
                kind: KeyEventKind::Press,
                state: KeyEventState::NONE,}) => KeyClass::Delete,
        Event::Key(KeyEvent{
                code: KeyCode::Left,
                modifiers: KeyModifiers::NONE,
                kind: KeyEventKind::Press,
                state: KeyEventState::NONE,}) => KeyClass::Left,
        Event::Key(KeyEvent{
                code: KeyCode::Right,
                modifiers: KeyModifiers::NONE,
                kind: KeyEventKind::Press,
                state: KeyEventState::NONE,}) => KeyClass::Right,
        Event::Key(KeyEvent{
                code: KeyCode::Up,
                modifiers: KeyModifiers::NONE,
                kind: KeyEventKind::Press,
                state: KeyEventState::NONE,}) => KeyClass::Up,
        Event::Key(KeyEvent{
                code: KeyCode::Down,
                modifiers: KeyModifiers::NONE,
                kind: KeyEventKind::Press,
                state: KeyEventState::NONE,}) => KeyClass::Down,
        Event::Key(KeyEvent{
                code: KeyCode::Char('c'),
                modifiers: KeyModifiers::CONTROL,
                kind: KeyEventKind::Press,
                state: KeyEventState::NONE,}) => KeyClass::Term,
        Event::Key(KeyEvent{
                code: KeyCode::Char(c),
                modifiers: KeyModifiers::NONE | KeyModifiers::SHIFT,
                kind: KeyEventKind::Press,
                state: KeyEventState:: NONE,}) => KeyClass::Chr(*c),
        _ => KeyClass::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_line_normal() {
        assert_eq!(parse_line("one two three"), vec!["one", "two", "three"]);
    }

    #[test]
    fn parse_line_double_quotes() {
        assert_eq!(parse_line("one \" two \" \"three four\""), vec!["one", " two ", "three four"]);
    }

    #[test]
    fn parse_line_single_quotes() {
        assert_eq!(parse_line("one \' two \' \'three four\'"), vec!["one", " two ", "three four"]);
    }

    #[test]
    fn parse_line_mixed_quotes() {
        assert_eq!(parse_line("one '\" two\" ' \"'three four'\""), vec!["one", "\" two\" ", "'three four'"]);
    }

    #[test]
    fn parse_line_escapes() {
        assert_eq!(parse_line("one \\  \\'two\\' \\\"three\\ four\\\" '\\five'"), vec!["one", " ", "'two'", "\"three four\"", "\\five"]);
    }

    #[test]
    fn extract_file_success() {
        let mut input = vec!["one".to_string(), "two".to_string(), ">".to_string(), "filename".to_string()];
        assert_eq!(extract_file(&mut input, ">"), Some("filename".to_string()));
        assert_eq!(input, vec!["one".to_string(), "two".to_string()]);
    }

    #[test]
    fn extract_file_no_filename() {
        let mut input = vec!["one".to_string(), "two".to_string(), ">".to_string()];
        assert_eq!(extract_file(&mut input, ">"), None);
        assert_eq!(input, vec!["one".to_string(), "two".to_string(), ">".to_string()]);
    }

    #[test]
    fn extract_file_no_specifier() {
        let mut input = vec!["one".to_string(), "two".to_string()];
        assert_eq!(extract_file(&mut input, ">"), None);
        assert_eq!(input, vec!["one".to_string(), "two".to_string()]);
    }
}