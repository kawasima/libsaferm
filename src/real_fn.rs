use std::sync::OnceLock;

const RTLD_NEXT: *mut libc::c_void = -1isize as *mut libc::c_void;

type UnlinkFn = unsafe extern "C" fn(*const libc::c_char) -> libc::c_int;
type UnlinkatFn =
    unsafe extern "C" fn(libc::c_int, *const libc::c_char, libc::c_int) -> libc::c_int;
type RemoveFn = unsafe extern "C" fn(*const libc::c_char) -> libc::c_int;
type RenameFn =
    unsafe extern "C" fn(*const libc::c_char, *const libc::c_char) -> libc::c_int;

static REAL_UNLINK: OnceLock<UnlinkFn> = OnceLock::new();
static REAL_UNLINKAT: OnceLock<UnlinkatFn> = OnceLock::new();
static REAL_REMOVE: OnceLock<RemoveFn> = OnceLock::new();
static REAL_RENAME: OnceLock<RenameFn> = OnceLock::new();

unsafe fn lookup(name: &[u8]) -> *mut libc::c_void {
    let ptr = libc::dlsym(RTLD_NEXT, name.as_ptr() as *const libc::c_char);
    if ptr.is_null() {
        let msg = b"[SAFERM] FATAL: dlsym failed\n";
        libc::write(2, msg.as_ptr() as *const libc::c_void, msg.len());
        libc::abort();
    }
    ptr
}

pub fn real_unlink() -> UnlinkFn {
    *REAL_UNLINK.get_or_init(|| unsafe { std::mem::transmute(lookup(b"unlink\0")) })
}

pub fn real_unlinkat() -> UnlinkatFn {
    *REAL_UNLINKAT.get_or_init(|| unsafe { std::mem::transmute(lookup(b"unlinkat\0")) })
}

pub fn real_remove() -> RemoveFn {
    *REAL_REMOVE.get_or_init(|| unsafe { std::mem::transmute(lookup(b"remove\0")) })
}

pub fn real_rename() -> RenameFn {
    *REAL_RENAME.get_or_init(|| unsafe { std::mem::transmute(lookup(b"rename\0")) })
}
