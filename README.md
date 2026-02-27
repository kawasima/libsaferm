# libsaferm

A shared library that acts as a **safety valve for file deletions**. It intercepts `unlink`, `unlinkat`, `remove`, and `rename` system calls via dynamic linker injection and enforces configurable allow/deny rules using glob patterns with priorities.

Think of it as a seatbelt for your filesystem — it won't stop you from driving, but it will prevent you from flying through the windshield when something calls `rm -rf` on a path it shouldn't.

## How It Works

```text
Application
    │  unlink("/etc/important.conf")
    ▼
libsaferm.so / .dylib  (injected via LD_PRELOAD or DYLD_INSERT_LIBRARIES)
    │  Resolve path → Evaluate rules
    ├─ ALLOW → forward to real libc unlink()
    └─ DENY  → return -1, errno = EACCES, log to stderr
```

The library is loaded before the application's own dependencies. Every call to `unlink`, `unlinkat`, `remove`, or `rename` passes through our hook first. The hook resolves the target path to an absolute form, evaluates it against a priority-sorted rule list, and either forwards the call to the real libc function or blocks it with `EACCES`.

### What gets hooked

| System call | What it does                       | How we protect                                           |
|-------------|------------------------------------|----------------------------------------------------------|
| `unlink`    | Delete a file                      | Block if path matches a deny rule                        |
| `unlinkat`  | Delete relative to a directory fd  | Resolve dirfd + path, then evaluate                      |
| `remove`    | C library wrapper for unlink/rmdir | Same as unlink                                           |
| `rename`    | Move/overwrite a file              | Protect the **destination** (the file being overwritten) |

### Platform mechanisms

| Platform | Injection method        | Hook mechanism                                        |
|----------|-------------------------|-------------------------------------------------------|
| Linux    | `LD_PRELOAD`            | `#[no_mangle]` symbol override + `dlsym(RTLD_NEXT)`   |
| macOS    | `DYLD_INSERT_LIBRARIES` | `__DATA,__interpose` section (dyld interposing)       |

On Linux, the library exports symbols with the same names as libc functions, shadowing them. The real functions are retrieved at runtime via `dlsym(RTLD_NEXT, ...)`.

On macOS, simple symbol shadowing doesn't work because `unlink` and friends are provided by `libsystem_kernel.dylib` and bound before inserted libraries are consulted. Instead, we use [dyld interposing](https://opensource.apple.com/source/dyld/dyld-97.1/include/mach-o/dyld-interposing.h) — a `__DATA,__interpose` section that tells dyld to rewrite all callers at load time.

## Configuration

Configuration is a TOML file. The path is read from the `SAFERM_CONF` environment variable, defaulting to `/etc/saferm.toml`.

```toml
# Default action when no rule matches: "allow" or "deny"
default_action = "allow"

# Rules are evaluated in priority order (highest first).
# The first matching rule wins.

# Deny deletion of everything under /etc/
[[rules]]
action = "deny"
path = "/etc/**"
priority = 100

# But allow /etc/resolv.conf to be updated
[[rules]]
action = "allow"
path = "/etc/resolv.conf"
priority = 200

# Protect database files
[[rules]]
action = "deny"
path = "/var/lib/mysql/**"
priority = 100
```

### Rule evaluation

Rules are sorted by priority (highest first) at load time. On each intercepted call:

1. Resolve the target path to an absolute, normalized form
2. Walk the rule list top-down
3. Return the action of the first rule whose glob pattern matches
4. If no rule matches, apply `default_action`

### Glob patterns

Patterns follow standard glob syntax:

| Pattern             | Matches                              |
|---------------------|--------------------------------------|
| `/etc/**`           | Everything under `/etc/` recursively |
| `/tmp/*.log`        | `.log` files directly in `/tmp/`     |
| `/var/lib/mysql/**` | All MySQL data files                 |
| `/home/deploy/.env` | Exact file path                      |

## Building

Requires Rust 1.70+ (for `OnceLock`).

```bash
cargo build --release
```

Output:

- Linux: `target/release/libsaferm.so`
- macOS: `target/release/libsaferm.dylib`

The release profile is tuned for minimal binary size (`opt-level = "z"`, LTO, symbol stripping, `panic = "abort"`).

## Installation

```bash
sudo make install
```

This installs:

- Library to `/usr/local/lib/libsaferm.{so,dylib}`
- Default config to `/etc/saferm.toml` (skipped if already exists)

To activate the guard for all commands in your shell, add to `~/.bashrc`, `~/.zshrc`, or equivalent:

```bash
# Linux
export LD_PRELOAD=/usr/local/lib/libsaferm.so

# macOS
export DYLD_INSERT_LIBRARIES=/usr/local/lib/libsaferm.dylib
```

Edit `/etc/saferm.toml` to configure your protection rules.

To customize the install paths:

```bash
sudo make install PREFIX=/opt/saferm CONFDIR=/opt/saferm/etc
```

To uninstall:

```bash
sudo make uninstall
```

## Usage

### Per-command (without installing)

```bash
# Linux
LD_PRELOAD=./target/release/libsaferm.so \
  SAFERM_CONF=./my-rules.toml \
  some_command

# macOS
DYLD_INSERT_LIBRARIES=./target/release/libsaferm.dylib \
  SAFERM_CONF=./my-rules.toml \
  some_command
```

### Session-wide via shell profile

After `make install` and adding the export to your shell profile, every command you run is guarded. The guard is transparent — allowed operations proceed with zero overhead beyond a glob match, and only denials produce visible output.

```console
$ rm /etc/important.conf
rm: cannot remove '/etc/important.conf': Permission denied
$ echo "still safe"
still safe
```

> **Note (macOS):** SIP prevents injection into system binaries under `/usr/bin/` and `/bin/` (they are arm64e-signed). Homebrew binaries, user-built programs, and anything in containers work fine. On Linux there is no such restriction.

### When a deletion is blocked

The application receives `EACCES` (permission denied), exactly as if the file were protected by filesystem permissions. A log line is written to stderr:

```text
[SAFERM] DENIED pid=12345 path="/etc/nginx/nginx.conf" rule="/etc/**"(pri=100)
```

## Demo

The `examples/` directory includes Go and Node.js programs that create files and attempt to delete them, demonstrating the guard in action.

```bash
./examples/run-demo.sh
```

The script automatically detects the OS, builds the library and demo programs, then runs each demo twice — once without the guard (all files deleted) and once with it (protected files survive).

Expected output with the guard enabled:

```text
=== Attempting to delete files ===
  BLOCKED: /tmp/guarded/secret.txt -> permission denied
  BLOCKED: /tmp/guarded/data.csv   -> permission denied
  DELETED: /tmp/guarded/temp.log

=== Attempting overwrite via rename ===
  BLOCKED: rename -> /tmp/guarded/secret.txt: permission denied

=== Remaining files ===
  /tmp/guarded/data.csv
  /tmp/guarded/rename_src.txt
  /tmp/guarded/secret.txt
```

`secret.txt` and `data.csv` are protected by the deny rule on `/tmp/guarded/**`. `temp.log` is deleted because a higher-priority allow rule (200 > 100) explicitly permits it.

## Design Principles

### Fail-open

The library must never break the host process. If the configuration file is missing, malformed, or a path cannot be resolved, the operation is **allowed**. This is a safety net, not a security jail.

| Failure                  | Behavior                                  |
|--------------------------|-------------------------------------------|
| Config file not found    | Log error to stderr, allow all operations |
| Config file parse error  | Log error to stderr, allow all operations |
| Path resolution fails    | Allow the operation                       |
| `dlsym` fails (Linux)    | Abort -- this indicates a broken libc     |

### No symlink resolution

Paths are normalized lexically (resolving `.` and `..`) but symlinks are **not** followed. The policy matches the path as the application sees it. If you need to protect a path that is accessed through a symlink, add a rule for the symlink path as well.

### Minimal dependencies

| Crate        | Purpose                                                 |
|--------------|---------------------------------------------------------|
| `libc`       | FFI types, `dlsym`, errno                               |
| `glob-match` | Fast glob matching (~180ns/match, zero transitive deps) |
| `basic-toml` | Lightweight TOML parser                                 |
| `serde`      | Deserialization for config                              |

## Limitations

- **Linux:** Requires glibc. Programs that issue raw syscalls (via `syscall(2)`) bypass the hook entirely.
- **macOS:** SIP-protected binaries ignore `DYLD_INSERT_LIBRARIES`. Containers or non-system binaries work fine.
- **Go on Linux:** Go's runtime uses raw syscalls on Linux, bypassing libc and therefore bypassing this library. On macOS, Go uses libc wrappers, so interposing works. If you need to guard Go programs on Linux, consider seccomp-based approaches instead.
- **No directory removal:** `rmdir` is not hooked. The library protects files, not directories.
- **No procfs, no dirfd resolution:** On systems without `/proc` (some containers), `unlinkat` with a real directory fd (not `AT_FDCWD`) cannot resolve the path and will fail-open.

## License

MIT
