/// `include_dir!` does not tell Cargo about files added to the embedded folder, so Cargo is told to watch the folder.
fn main() {
    println!("cargo:rerun-if-changed=../servers/build");
}
