use std::path::{Path, PathBuf};
use std::process::Command;

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("hado-unconstrained-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(dir: &Path, source: &str) -> PathBuf {
    let path = dir.join("main.hd");
    std::fs::write(&path, source).unwrap();
    path
}

fn hado() -> Command {
    Command::new(env!("CARGO_BIN_EXE_hado"))
}

fn run_ok(name: &str, source: &str, stdout: &[u8], code: i32) {
    let dir = scratch(name);
    let path = write(&dir, source);
    let check = hado().arg("check").arg(&path).output().unwrap();
    assert_eq!(
        check.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    let output = hado().arg("run").arg(&path).output().unwrap();
    assert_eq!(
        output.status.code(),
        Some(code),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, stdout, "{output:?}");
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn unconstrained_empty_list_and_option_run() {
    run_ok("list-length", "def main = List.length []\n", b"", 0);
    run_ok(
        "list-reverse",
        "def main = List.length (List.reverse [])\n",
        b"",
        0,
    );
    run_ok("none-eq", "def main = if None == None => 1 | 0\n", b"", 1);
    run_ok(
        "none-branch",
        "def main = if None | Some(_) => 1 | 0\n",
        b"",
        0,
    );
    run_ok(
        "is-some-none",
        "def main = if Option.is_some None => 1 | 0\n",
        b"",
        0,
    );
    run_ok("empty-list-eq", "def main = if [] == [] => 1 | 0\n", b"", 1);
    run_ok(
        "map-empty-eq",
        "def main = if Map.empty == Map.empty => 1 | 0\n",
        b"",
        1,
    );
    run_ok(
        "map-empty-list",
        "def main = List.length (Map.to_list Map.empty)\n",
        b"",
        0,
    );
}

#[test]
fn constrained_empty_values_keep_their_element_type() {
    run_ok(
        "unwrap-none",
        "def main = Option.unwrap_or None 7\n",
        b"",
        7,
    );
    run_ok(
        "map-empty-callback",
        "def main = List.length (List.map [] fn(x => x + 1))\n",
        b"",
        0,
    );
    run_ok(
        "some-eq",
        "def main = if Some(1) == Some(1) => 1 | 0\n",
        b"",
        1,
    );
}
