use std::process::Command;

fn show(url: &str) {
    Command::new("xdg-open").arg(url).status();
    std::process::Command::new("/usr/bin/open").arg(url).spawn();
    Command::new("explorer.exe").arg(url).spawn();
}
