// Stands in for Claude Code in tests: it installs itself, signs in at once, and does nothing else.
use std::{env, fs, path::PathBuf, process::exit};
fn main() {
    let a: Vec<String> = env::args().skip(1).collect();
    let bin = PathBuf::from(env::var("USERPROFILE").unwrap()).join(".local").join("bin");
    match a.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["install", "latest"] => {
            fs::create_dir_all(&bin).unwrap();
            fs::copy(env::current_exe().unwrap(), bin.join("claude.exe")).unwrap();
        }
        ["auth", "login"] => fs::write(bin.join("signed-in"), "").unwrap(),
        ["auth", "status"] => exit(if bin.join("signed-in").exists() { 0 } else { 1 }),
        ["--version"] => println!("2.1.358 (Claude Code)"),
        _ => exit(1),
    }
}
