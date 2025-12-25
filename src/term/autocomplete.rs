use trie_rs::{TrieBuilder, Trie};
use std::{env, fs};
use is_executable::IsExecutable;

pub struct Autocomplete {
    builtin_trie: Trie<u8>,
    executable_trie: Trie<u8>,
    ambiguous_autocomplete_hit: bool,
}

impl Autocomplete {
    #[must_use]
    pub fn new(builtins: Vec<String>) -> Autocomplete {
        Autocomplete { builtin_trie: {
            let mut builtin_trie = TrieBuilder::new();
            for builtin in builtins{
                builtin_trie.push(builtin);
            }
            builtin_trie.build()
        },
            executable_trie: {
                let mut executable_trie = TrieBuilder::new();
                if let Some(paths) = env::var_os("PATH"){
                    for path in env::split_paths(&paths){
                        if path.try_exists().is_ok_and(|x| x) && path.is_dir(){
                            for item in fs::read_dir(path).unwrap() {
                                let item = item.unwrap();
                                if item.path().is_executable() {
                                    let executable = item.file_name().into_string().unwrap();
                                    if cfg!(target_os = "windows") {
                                        executable_trie.push(&executable[..executable.len() - 4]);
                                    } else {
                                        executable_trie.push(&executable);
                                    }
                                }
                            }
                        }
                    }
                }
                executable_trie.build()
            },
            ambiguous_autocomplete_hit: false }
    }

    fn lcp(&self, mut executables: Vec<String>) -> Option<String> {
        if executables.len() > 1 {
            executables.sort_by_key(std::string::String::len);
            let shortest = &executables[0];
            for exec in &executables[1..]{
                //if &exec[..shortest.len()].to_string() != shortest {
                if ! exec.starts_with(shortest){
                    return None;
                }
            }
            return Some(shortest.clone());
        }
        None
    }

    pub fn reset_status(&mut self) {
        self.ambiguous_autocomplete_hit = false;
    }

    pub fn complete(&mut self, input: &str) -> String {
        let builtin_matches: Vec<String> = self.builtin_trie.predictive_search(input).collect();
        let executable_matches: Vec<String> = self.executable_trie.predictive_search(input).collect();
        if builtin_matches.len() == 1 {
            self.ambiguous_autocomplete_hit = false;
            builtin_matches[0].clone() + " "
        } else if executable_matches.len() == 1 {
            self.ambiguous_autocomplete_hit = false;
            executable_matches[0].clone() + " "
        } else if builtin_matches.is_empty() && executable_matches.is_empty() {
            self.ambiguous_autocomplete_hit = false;
            "\x07".to_string()
        } else if let Some(lcp) = self.lcp(executable_matches.clone()){
            self.ambiguous_autocomplete_hit = false;
            lcp
        } else if self.ambiguous_autocomplete_hit {
            let mut all: Vec<String> = builtin_matches.into_iter().chain(executable_matches).collect();
            all.sort();
            all.join("  ") + "\n"
        } else {
            self.ambiguous_autocomplete_hit = true;
            "\x07".to_string()
        }
    }
}