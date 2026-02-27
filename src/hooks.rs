use crate::config::Action;
use crate::logging;
use crate::policy;
use crate::resolve;
use crate::CONFIG;

fn check_allowed(resolved_path: Option<String>) -> bool {
    let config = match CONFIG.get() {
        Some(c) => c,
        None => return true, // Config not loaded; fail-open
    };

    let path = match resolved_path {
        Some(p) => p,
        None => return true, // Can't resolve path; fail-open
    };

    let decision = policy::evaluate(config, &path);

    match decision.action {
        Action::Allow => true,
        Action::Deny => {
            logging::log_denial(&path, decision.matched_rule.as_ref());
            false
        }
    }
}

fn deny() -> libc::c_int {
    unsafe {
        #[cfg(target_os = "linux")]
        {
            *libc::__errno_location() = libc::EACCES;
        }
        #[cfg(target_os = "macos")]
        {
            *libc::__error() = libc::EACCES;
        }
    }
    -1
}

// ============================================================
// Linux: LD_PRELOAD via #[no_mangle] symbol overrides + dlsym(RTLD_NEXT)
// ============================================================
#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use crate::real_fn;

    #[no_mangle]
    pub unsafe extern "C" fn unlink(pathname: *const libc::c_char) -> libc::c_int {
        let resolved = resolve::resolve_path(pathname);
        if check_allowed(resolved) {
            (real_fn::real_unlink())(pathname)
        } else {
            deny()
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn unlinkat(
        dirfd: libc::c_int,
        pathname: *const libc::c_char,
        flags: libc::c_int,
    ) -> libc::c_int {
        let resolved = resolve::resolve_path_at(dirfd, pathname);
        if check_allowed(resolved) {
            (real_fn::real_unlinkat())(dirfd, pathname, flags)
        } else {
            deny()
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn remove(pathname: *const libc::c_char) -> libc::c_int {
        let resolved = resolve::resolve_path(pathname);
        if check_allowed(resolved) {
            (real_fn::real_remove())(pathname)
        } else {
            deny()
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rename(
        oldpath: *const libc::c_char,
        newpath: *const libc::c_char,
    ) -> libc::c_int {
        let resolved = resolve::resolve_path(newpath);
        if check_allowed(resolved) {
            (real_fn::real_rename())(oldpath, newpath)
        } else {
            deny()
        }
    }
}

// ============================================================
// macOS: DYLD_INSERT_LIBRARIES via __DATA,__interpose section
//
// dyld replaces the original function pointer at load time.
// Each interpose entry is a pair: (replacement, original).
// The replacement function calls the original directly (no dlsym needed).
// ============================================================
#[cfg(target_os = "macos")]
mod platform {
    use super::*;

    // Import the real libc functions. On macOS these live in libSystem.
    extern "C" {
        fn unlink(pathname: *const libc::c_char) -> libc::c_int;
        fn unlinkat(
            dirfd: libc::c_int,
            pathname: *const libc::c_char,
            flags: libc::c_int,
        ) -> libc::c_int;
        fn remove(pathname: *const libc::c_char) -> libc::c_int;
        fn rename(
            oldpath: *const libc::c_char,
            newpath: *const libc::c_char,
        ) -> libc::c_int;
    }

    // Interpose entry: a pair of function pointers (replacement, original)
    #[repr(C)]
    struct InterposePair {
        replacement: *const (),
        original: *const (),
    }

    unsafe impl Sync for InterposePair {}

    unsafe extern "C" fn hook_unlink(pathname: *const libc::c_char) -> libc::c_int {
        let resolved = resolve::resolve_path(pathname);
        if check_allowed(resolved) {
            unlink(pathname)
        } else {
            deny()
        }
    }

    unsafe extern "C" fn hook_unlinkat(
        dirfd: libc::c_int,
        pathname: *const libc::c_char,
        flags: libc::c_int,
    ) -> libc::c_int {
        let resolved = resolve::resolve_path_at(dirfd, pathname);
        if check_allowed(resolved) {
            unlinkat(dirfd, pathname, flags)
        } else {
            deny()
        }
    }

    unsafe extern "C" fn hook_remove(pathname: *const libc::c_char) -> libc::c_int {
        let resolved = resolve::resolve_path(pathname);
        if check_allowed(resolved) {
            remove(pathname)
        } else {
            deny()
        }
    }

    unsafe extern "C" fn hook_rename(
        oldpath: *const libc::c_char,
        newpath: *const libc::c_char,
    ) -> libc::c_int {
        let resolved = resolve::resolve_path(newpath);
        if check_allowed(resolved) {
            rename(oldpath, newpath)
        } else {
            deny()
        }
    }

    // Place interpose entries in __DATA,__interpose section.
    // dyld reads this section and rewrites all callers to use our replacements.
    // After interposing, the `extern "C"` symbols above (unlink, etc.) will
    // point to the original implementations, not our hooks.
    #[used]
    #[link_section = "__DATA,__interpose"]
    static INTERPOSE_UNLINK: InterposePair = InterposePair {
        replacement: hook_unlink as *const (),
        original: unlink as *const (),
    };

    #[used]
    #[link_section = "__DATA,__interpose"]
    static INTERPOSE_UNLINKAT: InterposePair = InterposePair {
        replacement: hook_unlinkat as *const (),
        original: unlinkat as *const (),
    };

    #[used]
    #[link_section = "__DATA,__interpose"]
    static INTERPOSE_REMOVE: InterposePair = InterposePair {
        replacement: hook_remove as *const (),
        original: remove as *const (),
    };

    #[used]
    #[link_section = "__DATA,__interpose"]
    static INTERPOSE_RENAME: InterposePair = InterposePair {
        replacement: hook_rename as *const (),
        original: rename as *const (),
    };
}
