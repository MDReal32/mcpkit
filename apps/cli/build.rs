use std::path::Path;

/// The files the binary embeds. They are built by the client and servers packages and are not committed.
const EMBEDDED: [&str; 2] = ["../servers/build", "../client/build/index.html"];

/// Checks that the embedded files were built, and tells Cargo to watch them: `include_dir!` does not tell Cargo about
/// files added to the embedded folder.
fn main() {
    for path in EMBEDDED {
        println!("cargo:rerun-if-changed={path}");
        assert!(
            Path::new(path).exists(),
            "{path} is missing: it is built, not committed. Run `yarn build` (or `yarn nx build @usemcpkit/cli`) first."
        );
    }
}
