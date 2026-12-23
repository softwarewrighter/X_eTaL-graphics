//! What the X_eTaL at XETAL_COMMIT gives a program run through xetal-xg:
//! the words after its file as `[]ARGS`, and `.xtln` data imported with
//! `d_ata<` (try-3D-modelling-engines' ask T7).

use std::path::PathBuf;
use std::process::Command;

/// A fresh scratch directory under the repository's work/.
fn scratch(name: &str) -> PathBuf {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let dir = root.join("work/host-tests").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs `program` (written as FILE in a scratch directory with `data`
/// beside it as data.xtln) with `words` after it: its stdout and stderr.
fn run(name: &str, program: &str, data: &str, words: &[&str]) -> (bool, String, String) {
    let dir = scratch(name);
    std::fs::write(dir.join("data.xtln"), data).unwrap();
    std::fs::write(dir.join("prog.xtl"), program).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xetal-xg"))
        .arg("prog.xtl")
        .args(words)
        .current_dir(&dir)
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (out.status.success(), text(&out.stdout), text(&out.stderr))
}

#[test]
fn a_program_reads_the_words_after_its_file_options_included() {
    let (ok, out, err) = run(
        "args-words",
        "t_ally []ARGS\n[]ARGS\n",
        "x := 1\n",
        &["work/out.png", "-n", "5", "--verbose"],
    );
    assert!(ok, "{err}");
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.first(), Some(&"4"), "{out}");
    for word in ["work/out.png", "-n", "5", "--verbose"] {
        assert!(out.contains(word), "{word} missing from {out}");
    }
}

#[test]
fn a_program_without_words_has_none() {
    let (ok, out, err) = run("args-none", "t_ally []ARGS\n", "x := 1\n", &[]);
    assert!(ok, "{err}");
    assert_eq!(out.trim(), "0");
}

#[test]
fn a_program_imports_a_joint_table_from_xtln_data() {
    let data = "## A joint table: parent and rest angle a joint.\n\
                arm := ((\"parent\", 0 1 2), (\"rest\", 0.0 45.0 90.0))\n\
                name := \"arm\"\n";
    let program = "\"d:\" d_ata< \"data.xtln\"\nd:name\n'+ r_/ d:armRest\n";
    let (ok, out, err) = run("args-data", program, data, &[]);
    assert!(ok, "{err}");
    assert!(out.contains("arm"), "{out}");
    assert!(out.contains("135"), "{out}");
}
