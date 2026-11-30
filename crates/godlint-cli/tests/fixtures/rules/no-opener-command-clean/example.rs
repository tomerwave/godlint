use std::process::Command;

fn show(url: &str) {
    open::that(url).unwrap();
    Command::new("git").arg("status").status();
    Command::new("cmd").args(["/C", "start", url]).status();
    let file = std::fs::File::open(url);
}
