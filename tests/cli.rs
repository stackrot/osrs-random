use std::process::{Command, Stdio};

const BINARY: &str = env!("CARGO_BIN_EXE_osrs-random");

#[test]
fn output_stops_quietly_when_the_reader_closes_the_pipe() {
    for command in ["list-bosses", "list-skills", "version"] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let output = Command::new(BINARY)
            .args(["--offline", command])
            .stdout(writer)
            .stderr(Stdio::piped())
            .output()
            .unwrap();
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{command}: {errors}");
    }
}
