use std::process::Command;
use std::thread;
use std::time::Duration;

fn run_in_dir(name: &str, dir: &str, cmd: &str, args: &[&str]) -> bool {
    println!("\n==> [{}]", name);

    let ok = Command::new(cmd)
        .current_dir(dir)
        .args(args)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if ok {
        println!("[OK] {}", name);
    } else {
        println!("[FAIL] {}", name);
    }

    ok
}

fn update_obsidian_repo() {
    let path = "/home/whx828/obwlog";

    run_in_dir("Obsidian Fetch", path, "git", &["fetch"]);
    run_in_dir("Obsidian Reset", path, "git", &["reset", "--hard", "origin/main"]);
}

fn run(cmd: &str, args: &[&str]) -> bool {
    match Command::new(cmd).args(args).status() {
        Ok(status) => status.success(),
        Err(e) => {
            eprintln!("failed to run {}: {}", cmd, e);
            false
        }
    }
}

fn run_step(name: &str, cmd: &str, args: &[&str]) -> bool {
    println!("\n==> [{}] Running: {} {:?}", name, cmd, args);
    let ok = run(cmd, args);
    if ok {
        println!("[OK] {}", name);
    } else {
        println!("[FAIL] {}", name);
    }
    ok
}

fn keep_sudo_alive() {
    thread::spawn(|| {
        loop {
            let _ = Command::new("sudo").arg("-v").status();
            thread::sleep(Duration::from_secs(60));
        }
    });
}

fn main() {
    println!("=== Arch Unified Update Tool ===");

    run_step(
        "Fix broken pacman cache",
        "sudo",
        &["rm", "-f", "/var/cache/pacman/pkg/download-*"],
    );

    run_step("Sudo Auth", "sudo", &["-v"]);
    keep_sudo_alive();

    if !run_step("System Update", "sudo", &["pacman", "-Syu", "--noconfirm"]) {
        eprintln!("system update failed, aborting.");
        return;
    }

    run_step("AUR Update (paru)", "paru", &["-Syu", "--noconfirm"]);
    run_step("AUR Update (yay)", "yay", &["-Syu", "--noconfirm"]);

    run_step("Rustup", "rustup", &["update"]);

    run_step(
        "Neovim Plugins",
        "nvim",
        &["--headless", "+Lazy! sync", "+qa"],
    );

    update_obsidian_repo();

    run_step("Cache Clean (paru)", "paru", &["-Scc", "--noconfirm"]);
    run_step("Cache Clean (yay)", "yay", &["-Scc", "--noconfirm"]);

    println!("\n=== All Tasks Finished ===");
}

