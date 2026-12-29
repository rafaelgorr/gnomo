use std::env;
use std::io;
use std::path::PathBuf;

pub fn get_exe_dir() -> io::Result<PathBuf> {
    let exe_path = env::current_exe()?;
    let exe_dir = exe_path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "Executable has no parent directory",
        )
    })?;

    Ok(exe_dir.to_path_buf())
}
