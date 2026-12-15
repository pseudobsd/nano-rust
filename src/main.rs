use nano_rust::editor::Editor;
use std::env;
use std::io;

// PS5: link psshd's runtime (std glue, emulated-PTY shim); see Cargo.toml.
#[cfg(target_vendor = "sie")]
use psshd as _;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--version" | "-V") => {
            println!("nano {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some("--help" | "-h") => {
            println!("usage: nano [file ...]\n       nano --version | --help");
            return Ok(());
        }
        _ => {}
    }
    // grab all arguments after 'xnano' on command line
    let filenames: Vec<String> = args.into_iter().skip(1).collect();

    // pass vector of 'xnano' and arguments
    let mut editor = Editor::new(filenames);
    editor.run()
}
