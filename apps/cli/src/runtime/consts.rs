/// The uv release usemcpkit downloads for itself. It names uv's folder; the urls in `UV_DOWNLOADS` must be of this
/// release.
pub const UV_VERSION: &str = "0.14.0";

/// Where usemcpkit's uv is downloaded from, by operating system and architecture. Each archive's checksum is next to
/// it, at the same url with `.sha256`. Linux uses the static musl build, which runs on every distribution.
pub const UV_DOWNLOADS: &[(&str, &str, &str)] = &[
    (
        "macos",
        "aarch64",
        "https://github.com/astral-sh/uv/releases/download/0.14.0/uv-aarch64-apple-darwin.tar.gz",
    ),
    (
        "macos",
        "x86_64",
        "https://github.com/astral-sh/uv/releases/download/0.14.0/uv-x86_64-apple-darwin.tar.gz",
    ),
    (
        "linux",
        "aarch64",
        "https://github.com/astral-sh/uv/releases/download/0.14.0/uv-aarch64-unknown-linux-musl.tar.gz",
    ),
    (
        "linux",
        "x86_64",
        "https://github.com/astral-sh/uv/releases/download/0.14.0/uv-x86_64-unknown-linux-musl.tar.gz",
    ),
];

/// How long a download may take, in seconds.
pub const DOWNLOAD_TIMEOUT_SECONDS: u64 = 300;

/// The folder under the runtime folder that keeps usemcpkit's uv, one folder per version.
pub const UV_FOLDER: &str = "uv";

/// The folder under the runtime folder that keeps uv's cache.
pub const CACHE_FOLDER: &str = "cache";

/// The folder under the runtime folder that keeps the Python versions uv installs.
pub const PYTHON_FOLDER: &str = "python";

/// The folder under the runtime folder that keeps the local programs, one folder per package and version.
pub const PROGRAMS_FOLDER: &str = "programs";

/// The variables of the user's environment a local program keeps: what finds files, temporary space, the language,
/// proxies and certificate authorities. Everything else is dropped, so the user's own settings for the program do not
/// mix with the site's.
pub const KEPT_VARIABLES: &[&str] = &[
    "PATH",
    "HOME",
    "USERPROFILE",
    "TMPDIR",
    "TEMP",
    "LANG",
    "SYSTEMROOT",
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "NO_PROXY",
    "https_proxy",
    "http_proxy",
    "no_proxy",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "REQUESTS_CA_BUNDLE",
];
