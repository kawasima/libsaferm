mod config;
mod hooks;
mod logging;
mod policy;
#[cfg(target_os = "linux")]
mod real_fn;
mod resolve;

use config::Config;
use std::sync::OnceLock;

pub(crate) static CONFIG: OnceLock<Config> = OnceLock::new();

#[used]
#[allow(non_upper_case_globals)]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static __init: unsafe extern "C" fn() = {
    unsafe extern "C" fn init() {
        match Config::load() {
            Ok(cfg) => {
                let _ = CONFIG.set(cfg);
            }
            Err(msg) => {
                let prefix = b"[SAFERM] CONFIG ERROR: ";
                libc::write(2, prefix.as_ptr() as *const _, prefix.len());
                libc::write(2, msg.as_ptr() as *const _, msg.len());
                libc::write(2, b"\n".as_ptr() as *const _, 1);
            }
        }
    }
    init
};
