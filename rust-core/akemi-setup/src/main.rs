//! Wizard de primeira vez da Akemi: `akemi-setup [pasta]`.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(akemi_setup::executar(&args));
}
