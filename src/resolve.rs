use std::ffi::{CStr, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// Resolve a C string path to an absolute normalized path string.
/// Returns None if the pointer is null or resolution fails.
pub fn resolve_path(pathname: *const libc::c_char) -> Option<String> {
    if pathname.is_null() {
        return None;
    }
    let c_str = unsafe { CStr::from_ptr(pathname) };
    let os_str = OsStr::from_bytes(c_str.to_bytes());
    let path = Path::new(os_str);

    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        let cwd = get_cwd()?;
        cwd.join(path)
    };

    Some(normalize_path(&abs))
}

/// Resolve a path relative to a directory file descriptor (for unlinkat).
/// dirfd can be AT_FDCWD (use CWD) or an actual open directory fd.
pub fn resolve_path_at(dirfd: libc::c_int, pathname: *const libc::c_char) -> Option<String> {
    if pathname.is_null() {
        return None;
    }
    let c_str = unsafe { CStr::from_ptr(pathname) };
    let os_str = OsStr::from_bytes(c_str.to_bytes());
    let path = Path::new(os_str);

    if path.is_absolute() {
        return Some(normalize_path(&path.to_path_buf()));
    }

    if dirfd == libc::AT_FDCWD {
        return resolve_path(pathname);
    }

    // Resolve dirfd to its directory path
    let dir = resolve_dirfd(dirfd)?;
    Some(normalize_path(&dir.join(path)))
}

/// Resolve a file descriptor to its directory path.
#[cfg(target_os = "linux")]
fn resolve_dirfd(dirfd: libc::c_int) -> Option<PathBuf> {
    let fd_link = format!("/proc/self/fd/{}\0", dirfd);
    let mut buf = [0u8; libc::PATH_MAX as usize];
    let len = unsafe {
        libc::readlink(
            fd_link.as_ptr() as *const libc::c_char,
            buf.as_mut_ptr() as *mut libc::c_char,
            buf.len() - 1,
        )
    };
    if len < 0 {
        return None;
    }
    let dir_str = OsStr::from_bytes(&buf[..len as usize]);
    Some(PathBuf::from(dir_str))
}

/// Resolve a file descriptor to its directory path.
#[cfg(target_os = "macos")]
fn resolve_dirfd(dirfd: libc::c_int) -> Option<PathBuf> {
    let mut buf = [0u8; libc::PATH_MAX as usize];
    let ret = unsafe { libc::fcntl(dirfd, libc::F_GETPATH, buf.as_mut_ptr()) };
    if ret < 0 {
        return None;
    }
    let c_str = unsafe { CStr::from_ptr(buf.as_ptr() as *const libc::c_char) };
    Some(PathBuf::from(OsStr::from_bytes(c_str.to_bytes())))
}

fn get_cwd() -> Option<PathBuf> {
    let mut buf = [0u8; libc::PATH_MAX as usize];
    let ret = unsafe { libc::getcwd(buf.as_mut_ptr() as *mut libc::c_char, buf.len()) };
    if ret.is_null() {
        return None;
    }
    let cwd_cstr = unsafe { CStr::from_ptr(buf.as_ptr() as *const libc::c_char) };
    Some(PathBuf::from(OsStr::from_bytes(cwd_cstr.to_bytes())))
}

/// Normalize path by resolving `.` and `..` components lexically
/// (without touching the filesystem).
fn normalize_path(path: &Path) -> String {
    let mut components = Vec::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                components.pop();
            }
            std::path::Component::CurDir => {}
            other => components.push(other),
        }
    }
    let result: PathBuf = components.iter().collect();
    result.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn resolve_absolute_path() {
        let path = CString::new("/etc/passwd").unwrap();
        let result = resolve_path(path.as_ptr());
        assert_eq!(result, Some("/etc/passwd".to_string()));
    }

    #[test]
    fn resolve_path_with_dotdot() {
        let path = CString::new("/etc/../tmp/file.txt").unwrap();
        let result = resolve_path(path.as_ptr());
        assert_eq!(result, Some("/tmp/file.txt".to_string()));
    }

    #[test]
    fn resolve_null_returns_none() {
        let result = resolve_path(std::ptr::null());
        assert_eq!(result, None);
    }

    #[test]
    fn normalize_removes_dots() {
        assert_eq!(normalize_path(Path::new("/a/./b/../c")), "/a/c");
        assert_eq!(normalize_path(Path::new("/a/b/c")), "/a/b/c");
        assert_eq!(normalize_path(Path::new("/")), "/");
    }
}
