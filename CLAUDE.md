# libsaferm

A shared library that hooks file-deletion syscalls via LD_PRELOAD / DYLD_INSERT_LIBRARIES and enforces rule-based (glob + priority) allow/deny decisions from a TOML config.

## Language

All source code, documentation, comments, and commit messages in this project MUST be written in English.

## Build & Test

```bash
cargo build --release    # target/release/libsaferm.{so,dylib}
cargo test               # unit tests (config, policy, resolve)
./examples/run-demo.sh   # run Go/Node.js demos end-to-end
```

## Architecture

```text
lib.rs        Constructor (.init_array), OnceLock<Config>
config.rs     TOML config parsing (SAFERM_CONF env, default /etc/saferm.toml)
hooks.rs      Linux: #[no_mangle] + dlsym / macOS: __DATA,__interpose
policy.rs     Evaluate glob rules in descending priority order, return first match
resolve.rs    Path resolution (relative→absolute, dirfd→path: Linux=/proc, macOS=fcntl)
real_fn.rs    Linux only: dlsym(RTLD_NEXT) wrappers
logging.rs    Denial logging to stderr
```

## Design Principles

- **Fail-open**: If config loading or path resolution fails, allow the operation (never break the host process)
- **Hooked syscalls**: unlink, unlinkat, remove, rename (rename protects the destination path only)
- **Minimize hot-path allocations**: PolicyDecision uses lifetime references instead of cloning
- **panic = "abort"**: No unwinding needed; keep the hot path free of panicking code

## Coding Conventions

- Limit `unsafe` code to hook functions and FFI calls; wrap them with safe abstractions
- Isolate Linux/macOS differences with `#[cfg(target_os)]` (hooks.rs, resolve.rs)
- Write tests in `#[cfg(test)] mod tests` within each module
