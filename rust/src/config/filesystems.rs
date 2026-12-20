use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    // PHP/Twill хранит загрузки в корневом storage/app/public; Rust отдаёт их
    // через /storage для локального image service и прямых ссылок.
    filesystems.add_disk(
        "public",
        LocalDisk::new("../storage/app/public").mount("/storage").public(),
    );

    filesystems
}
