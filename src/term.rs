#![warn(clippy::pedantic)] 
use std::{env, fs::File, io::{self, Stderr, Stdout, Write}, collections::HashMap};
use std::path::PathBuf;
use crossterm::{cursor, event::read, execute, terminal::{self, disable_raw_mode, enable_raw_mode}};
use std::process::{Command, Stdio};
use std::thread;

use crate::term::{autocomplete::Autocomplete, history::History};
use crate::term::util::{get_keyclass, KeyClass, parse_line, parse_command_pipeline, extract_stdout_files, extract_stderr_files, is_executable_command};

pub mod history;
pub mod autocomplete;
pub mod util;
pub struct Terminal {
    stdout: Stdout,
    stderr: Stderr,
    prompt: String,
    input: String,
    input_pos: usize,
    history: History,
    builtins: HashMap<String, fn(&mut Terminal, Vec<String>) -> String>,
    autocomplete: Autocomplete
}

impl Default for Terminal {
    fn default() -> Terminal {
        Terminal {
            stdout: io::stdout(),
            stderr: io::stderr(),
            prompt: "$ ".to_string(),
            input: String::new(),
            input_pos: 0,
            history: History::default(),
            builtins: HashMap::from([
                ("pwd".to_string(), Terminal::pwd as fn(&mut Terminal, Vec<String>) -> String),
                ("cd".to_string(), Terminal::cd as fn(&mut Terminal, Vec<String>) -> String),
                ("type".to_string(), Terminal::check_type as fn(&mut Terminal, Vec<String>) -> String),
                ("echo".to_string(), Terminal::echo as fn(&mut Terminal, Vec<String>) -> String),
                ("history".to_string(), Terminal::history as fn(&mut Terminal, Vec<String>) -> String),
            ]),
            autocomplete: Autocomplete::new(vec!["pwd".to_string(), "cd".to_string(), "type".to_string(), "echo".to_string(), "history".to_string(), "exit".to_string()])
        }
    }
}

impl Terminal {
    pub fn repl(&mut self) {
        enable_raw_mode().unwrap();
        write!(self.stdout, "{}", self.prompt).unwrap();
        self.stdout.flush().unwrap();
        self.input = String::new();

        loop {
            match get_keyclass(&read().unwrap()) {
                KeyClass::Term => break,
                KeyClass::Tab => {
                    let completion = self.autocomplete.complete(&self.input);
                    if completion == "\x07" {
                        write!(self.stdout, "{completion}").unwrap();
                    } else if completion.chars().last().unwrap() == '\n'{
                        write!(self.stdout, "\r{}{completion}{}{}", self.prompt, self.prompt, self.input).unwrap();
                    } else {
                        self.clear_lines();
                        write!(self.stdout, "{completion}").unwrap();
                        self.input = completion;
                        self.input_pos = self.input.len();
                    }
                    self.stdout.flush().unwrap();
                },
                KeyClass::None => (),
                other => {
                    self.autocomplete.reset_status();
                    match other {
                        KeyClass::Enter => {
                            let input = self.input.trim().to_string();
                            if ! input.is_empty() {
                                self.history.add_line(self.input.clone());
                                self.history.nuke_index();
                            }

                            write!(self.stderr, "\r").unwrap();
                            self.stderr.flush().unwrap();
                            disable_raw_mode().unwrap();
                            writeln!(self.stdout).unwrap();

                            if self.pipe(&input){
                                break;
                            }

                            enable_raw_mode().unwrap();
                            write!(self.stdout, "\r{}", self.prompt).unwrap();
                            self.stdout.flush().unwrap();
                            self.input = String::new();
                            self.input_pos = 0;
                        },
                        KeyClass::Up => {
                            if ! self.history.is_empty() {
                                self.history.dec_index();
                                self.fill_history();
                            } 
                        },
                        KeyClass::Down => {
                            if self.history.has_index() {
                                self.history.inc_index();
                                self.fill_history();
                            }
                        },
                        KeyClass::Left => self.input_left(),
                        KeyClass::Right => self.input_right(),
                        KeyClass::Backspace => self.backspace(),
                        KeyClass::Delete => self.delete(),
                        KeyClass::Chr(c) => self.add_input(c),
                        _ => ()
                    }
                }
            }
        }
        disable_raw_mode().unwrap();
    }

    fn clear_lines(&mut self) {
        let clear: String = std::iter::repeat_n(" ", self.input.len()).collect();
        self.cursor_to_prompt();
        write!(self.stdout, "{clear}").unwrap();
        self.stdout.flush().unwrap();
        self.cursor_to_prompt();
    }

    fn cursor_to_prompt(&mut self) {
        let up: u16 = self.lines_above().try_into().unwrap_or_default();
        if up > 0 {
            execute!(self.stdout, cursor::MoveToPreviousLine(up)).unwrap();
        }
        let right: u16 = self.prompt.len().try_into().unwrap_or_default();
        execute!(self.stdout, cursor::MoveToColumn(right)).unwrap();
    }

    fn cursor_to_index(&mut self, index: usize) {
        self.cursor_to_prompt();
        if index + 1 > self.width() - self.prompt.len() {
            let rows = (index + self.prompt.len() - self.width()) / self.width() + 1;
            let col: usize;
            if rows == 1 {
                col = index + self.prompt.len() - self.width();
            } else {
                col = (index + self.prompt.len() - self.width()) - (rows - 1) * self.width();
            }
            execute!(self.stdout, cursor::MoveToNextLine(rows.try_into().unwrap())).unwrap();
            execute!(self.stdout, cursor::MoveToColumn(col.try_into().unwrap())).unwrap();
        } else {
            execute!(self.stdout, cursor::MoveRight(index.try_into().unwrap())).unwrap();
        }
        self.input_pos = index;
    }

    fn add_input(&mut self, c: char) {
        self.input.insert(self.input_pos, c);
        let remainder = &self.input[self.input_pos..];

        if ! remainder.is_empty() {
            if self.cursor_col() + remainder.len() <= self.width() { //if the part of input past the cursor doesn't wrap past endline
                let next_col = self.cursor_col() + 1;
                write!(self.stdout, "{remainder}").unwrap();
                if next_col == self.width(){
                    write!(self.stdout, "\n").unwrap();
                    execute!(self.stdout, cursor::MoveToNextLine(1)).unwrap();
                } else {
                    execute!(self.stdout, cursor::MoveToColumn(next_col.try_into().unwrap())).unwrap();
                }
                self.input_pos += 1;
            } else { //else account for the wrapping
                write!(self.stdout, "{remainder}").unwrap();
                self.stdout.flush().unwrap();
                let original_pos = self.input_pos + 1;
                self.input_pos = self.input.len() - 1; // - 1;
                self.cursor_to_index(original_pos);
            }        
        } else {
            self.input_pos += 1;
        }

        self.stdout.flush().unwrap();
    }

    fn handle_input_remainder(&mut self, remainder: String) {
        if ! remainder.is_empty() {
            if self.cursor_col() + remainder.len() < self.width() { //if the part of input past the cursor doesn't wrap past endline
                write!(self.stdout, "{remainder}").unwrap();
                let left_move: usize = remainder.len();
                execute!(self.stdout, cursor::MoveLeft(left_move.try_into().unwrap())).unwrap();
            } else { //else account for the wrapping
                write!(self.stdout, "{remainder}").unwrap();
                self.stdout.flush().unwrap();
                let original_pos = self.input_pos;
                self.input_pos = self.input.len();
                self.cursor_to_index(original_pos);
            }
        } 
    }

    fn input_left(&mut self) {
        if self.lines_above() == 0 {
            if self.cursor_col() > self.prompt.len() {
                execute!(self.stdout, cursor::MoveLeft(1)).unwrap();
            }
        } else {
            if self.cursor_col() > 0 {
                execute!(self.stdout, cursor::MoveLeft(1)).unwrap();
            } else {
                execute!(self.stdout, cursor::MoveToPreviousLine(1)).unwrap();
                let last_col = self.width() - 1;
                execute!(self.stdout, cursor::MoveToColumn(last_col.try_into().unwrap())).unwrap();
            }
        }
        self.input_pos = self.input_pos.saturating_sub(1);
    }

    fn input_right(&mut self) {
        if ! self.input.is_empty() && self.input_pos < self.input.len() {
            self.input_pos += 1;
            if self.cursor_col() < self.width() - 1 {
                execute!(self.stdout, cursor::MoveRight(1)).unwrap();
            } else {
                execute!(self.stdout, cursor::MoveToNextLine(1)).unwrap();
            }
        }
    }

    fn delete(&mut self) {
        if self.input_pos < self.input.len() {
            self.input.remove(self.input_pos);
            let remainder = self.input[self.input_pos..].to_string();
            self.handle_input_remainder(remainder + " ");
        }
    }

    fn backspace(&mut self) {
        if self.input_pos > 0 {
            self.input_left();
            self.delete();
        }
    }

    fn lines_above(&self) -> usize{
        (self.input_pos + self.prompt.len()) / self.width()
    }

    fn cursor_col(&self) -> usize{
        usize::from(cursor::position().unwrap_or((0,0)).0)
    }

    fn width(&self) -> usize {
        usize::from(terminal::size().unwrap_or((0,0)).0)
    }

    fn fill_history(&mut self) {
        self.clear_lines();
        self.input = self.history.get_line();
        self.input_pos = self.input.len();
        write!(self.stdout, "{}", self.input).unwrap();
        self.stdout.flush().unwrap();
    }

    fn pipe(&mut self, input: &str) -> bool{
        let cargs = parse_line(input);
        let cmds = parse_command_pipeline(cargs);
        let l = cmds.len();

        if cmds.is_empty() {
            self.write_output(String::new(), None);
        } else{
            let mut last_kid : Option<std::process::Child> = None;
            let mut last_builtin_out : Option<String> = None; 

            for (i, line) in cmds.into_iter().enumerate() {
                let cmd = line[0].clone();

                if cmd == "exit" {
                    return true;
                }

                let mut args: Vec<String> = Vec::from(&line[1..]);
                let mut stdout_file: Option<File> = None;
                let mut stderr_file: Option<File> = None;

                if i == l - 1 {
                    stdout_file = extract_stdout_files(&mut args);
                    stderr_file = extract_stderr_files(&mut args);
                }

                if self.is_builtin(&cmd) {
                    let mut stdin_stream: Vec<String> = args;
                    if let Some(kid) = last_kid {
                        let output = String::from_utf8(kid.wait_with_output().expect("failed to execute pipeline").stdout).unwrap_or_default();
                        stdin_stream.append(&mut parse_line(&output));
                    }
                    if let Some(last_builtin) = last_builtin_out {
                        stdin_stream.append(&mut parse_line(last_builtin.trim()));
                    }

                    let this_builtin_out: String = self.run_builtin(cmd, stdin_stream);
                    
                    if i == l - 1 {
                        self.write_output(this_builtin_out.clone(), stdout_file);
                    }
                    last_builtin_out = Some(this_builtin_out);
                    last_kid = None;
                } else if let Some(_path) = is_executable_command(&cmd) {
                    let mut executable: String = cmd.clone();
                    if cfg!(target_os = "windows") {
                        executable += ".exe";
                    }

                    let mut next_command = Command::new(executable);
                    next_command.args(args);

                    if let Some(kid) = last_kid.as_mut() {
                        next_command.stdin(Stdio::from(kid.stdout.take().unwrap()));
                    } else if last_builtin_out.is_some() {
                        next_command.stdin(Stdio::piped());
                    }

                    if i == l - 1 {
                        if let Some(f) = stdout_file{
                            next_command.stdout(Stdio::from(f));
                        } else{
                            next_command.stdout(Stdio::inherit());
                        }
                        if let Some(f) = stderr_file{
                            next_command.stderr(Stdio::from(f));
                        } else {
                            next_command.stderr(Stdio::inherit());
                        }
                    } else {
                        next_command.stdout(Stdio::piped());
                        next_command.stderr(Stdio::inherit());
                    }

                    last_kid = Some(next_command.spawn().unwrap());

                    if let Some(ref mut the_kid) = last_kid{
                        if let Some( stdin_stream) = last_builtin_out{
                            let mut kid_stdin = the_kid.stdin.take().expect("failed to open stdin");
                            thread::spawn(move || {
                                kid_stdin.write_all(stdin_stream.as_bytes()).expect("failed to write to stdin");
                            });
                            last_builtin_out = None;
                        }
                        if i == l - 1 {
                            the_kid.wait().expect("failed to execute pipeline");
                        }
                    }
                } else {
                    writeln!(self.stdout, "{cmd}: not found").unwrap();
                }
                
            }
        }
        false
    }

    fn write_output(&mut self, output: String, stdout_file: Option<File>) {
        if let Some(mut f) = stdout_file {
            f.write_all(format!("{output}\n").as_bytes()).unwrap();
        } else if ! output.is_empty(){
            enable_raw_mode().unwrap();
            writeln!(self.stdout, "{output}").unwrap();
            self.stdout.flush().unwrap();
        }
    }

    fn is_builtin(&self, cmd: &String) -> bool {
        self.builtins.contains_key(cmd)
    }

    fn run_builtin(&mut self, cmd: String, args: Vec<String>) -> String {
        self.builtins[&cmd](self, args)
    }

    fn pwd(&mut self, _args: Vec<String>) -> String{
        env::current_dir().unwrap().display().to_string()
    }

    fn cd(&mut self, args: Vec<String>) -> String{
        let directory = args.into_iter().next();
        let Some(path) = directory else {
            return "cd: must specify directory".to_string();
        };

        if path == "~" && let Some(home) = env::var_os("HOME"){
            let dir = PathBuf::from(home);
            if dir.exists(){
                env::set_current_dir(dir).unwrap();
                return String::new();
            }
        }

        let dir = PathBuf::from(&path);
        if dir.exists(){
            env::set_current_dir(dir).unwrap();
            return String::new();
        } 
    format!("cd: {path}: No such file or directory")
    }

    fn check_type(&mut self, args: Vec<String>) -> String{
        let input = args.into_iter().next();
        if let Some(query) = input {
            if query == "exit" || self.builtins.contains_key(&query){
                return format!("{query} is a shell builtin");
            } else if let Some(path) = util::is_executable_command(query.as_str()){
                return format!("{query} is {path}");
            }
            return format!("{query}: not found");
        }
        "type: must specify query".to_string()
    }

    fn echo(&mut self, args: Vec<String>) -> String{
        args.join(" ")
    }

    fn history(&mut self, args:Vec<String>) -> String{
        if let Some(first) = args.first(){
            if let Ok(n) = first.parse::<usize>(){
                return self.history.as_string(Some(n))
            } else if first == "-r" {
                if let Some(file) = args.get(1){
                    self.history.read_from(Some(file.clone()));
                    return String::new();
                }
                return "error: no file specified".to_string(); 
            } else if first == "-w" {
                if let Some(file) = args.get(1) {
                    self.history.write_to(Some(file.clone()));
                    return String::new();
                }
                return "error: no file specified".to_string();
            } else if first == "-a" {
                if let Some(file) = args.get(1) {
                    self.history.append_to(Some(file.clone()));
                    return String::new();
                }
                return "error: no file specified".to_string();
            }
        } else {
            return self.history.as_string(None);
        }
        String::new()
    }
}