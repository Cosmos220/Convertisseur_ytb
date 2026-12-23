use std::process::{Command, Stdio};

fn is_available(program: &str, version_arg: &str) -> bool {
    Command::new(program)
        .arg(version_arg)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// Renvoie le nom des outils introuvables.
pub fn missing_tools() -> Vec<&'static str> {
    // ffmpeg attend -version (un seul tiret), yt-dlp attend --version
    [("yt-dlp", "--version"), ("ffmpeg", "-version")]
        .into_iter()
        .filter(|&(program, version_arg)| !is_available(program, version_arg))
        .map(|(program, _)| program)
        .collect()
}
