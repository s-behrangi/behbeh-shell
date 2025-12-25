use std::{env, fs::{self, OpenOptions}, io::Write, cmp::min};

pub struct History {
    lines: Vec<String>,
    index: Option<usize>,
    last_appended: usize,
}

impl Default for History {
    fn default() -> History {
        History {
            lines: Vec::new(),
            index: None,
            last_appended: 0,
        }
    }
}

impl History {
    pub fn has_index(&mut self) -> bool {
         self.index.is_some()
    }

    pub fn is_empty(&mut self) -> bool{
        self.lines.is_empty()
    }

    pub fn add_line(&mut self, line: String) {
        self.lines.push(line);
    }

    #[must_use]
    pub fn get_line(&self) -> String {
        self.lines[self.index.unwrap_or(0)].clone()
    }

    pub fn dec_index(&mut self) {
        if let Some(mut n) = self.index {
            n = n.saturating_sub(1);
            self.index = Some(n);
        } else {
            self.index = Some(self.lines.len() - 1);
        }
    }

    pub fn inc_index(&mut self) {
        if let Some(mut n) = self.index {
            n = min(n + 1, self.lines.len() - 1);
            self.index = Some(n);
        }
    }

    pub fn nuke_index(&mut self) {
        self.index = None;
    }

    pub fn read_from(&mut self, path: Option<String>) {
        let p = path.unwrap_or(env::var_os("HISTFILE").unwrap_or_default().into_string().unwrap_or_default());
        let contents = fs::read_to_string(p)
            .expect("No history file...");
        self.lines = contents.split('\n')
                        .map(|x| x.trim().to_string())
                        .filter(|x| !x.is_empty())
                        .collect();
        self.last_appended = self.lines.len();
    }

    pub fn write_to(&mut self, path: Option<String>) {
        let p = path.unwrap_or(env::var_os("HISTFILE").unwrap_or_default().into_string().unwrap_or_default());
        let mut f = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(p)
            .expect("Failed to open history file...");
        self.last_appended = self.lines.len();
        for line in &self.lines {
            f.write_all(line.as_bytes()).unwrap();
            f.write_all(b"\n").unwrap();
        }
    }

    pub fn append_to(&mut self, path: Option<String>) {
        let p = path.unwrap_or(env::var_os("HISTFILE").unwrap_or_default().into_string().unwrap_or_default());
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
            .expect("Failed to open history file...");
        self.last_appended = self.lines.len();
        for line in &self.lines {
            f.write_all(line.as_bytes()).unwrap();
            f.write_all(b"\n").unwrap();
        }
    }

    #[must_use]
    pub fn as_string(&self, n: Option<usize>) -> String {
        let index: usize;
        if let Some(count) = n {
            index = self.lines.len() - count;
        } else {
            index = 0;
        }
        let mut as_string = String::new();
        for (i, line) in self.lines[index..].iter().enumerate() {
            as_string.push_str(format!("    {}  {line}\n", i + index + 1).as_str());
        }
        as_string[..as_string.len() - 1].to_string()
    }
}