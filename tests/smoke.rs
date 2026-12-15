//! Smoke test: open a temp file, insert text, save, compare bytes.
//!
//! No tty is needed. `Editor::save_file` prompts on the terminal, so the test
//! writes the buffer the way `save_file` does (`Rope::write_to`).

use nano_rust::editor::edit::EditExt;
use nano_rust::editor::Editor;
use std::fs::{self, File};
use std::io::BufWriter;

#[test]
fn open_insert_save_bytes() {
    let path = std::env::temp_dir().join(format!("nano-rust-smoke-{}.txt", std::process::id()));
    fs::write(&path, "hello\n").unwrap();

    let mut ed = Editor::new(vec![path.to_string_lossy().into_owned()]);
    assert_eq!(ed.buffer.to_string(), "hello\n");

    // cursor starts at (0, 0): insert at the start of the file
    ed.paste_text("abc ");
    assert_eq!(ed.buffer.to_string(), "abc hello\n");

    ed.buffer
        .write_to(BufWriter::new(File::create(&path).unwrap()))
        .unwrap();

    let bytes = fs::read(&path).unwrap();
    let _ = fs::remove_file(&path);
    assert_eq!(bytes, b"abc hello\n");
}
