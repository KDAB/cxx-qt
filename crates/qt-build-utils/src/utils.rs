//! Helper functions

// SPDX-FileCopyrightText: 2025 Klarälvdalens Datakonsult AB, a KDAB Group company <info@kdab.com>
// SPDX-FileContributor: Andrew Hayzen <andrew.hayzen@kdab.com>
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::{path::Path, process::Command};

/// Whether Cargo is building in debug mode
pub fn is_debug() -> bool {
    is_debug_value(std::env::var("DEBUG").ok().as_deref())
}

/// Whether the value of the `DEBUG` variable of a build script means a debug build.
/// Cargo sets it to `false` for a profile without debug info, such as `release`.
fn is_debug_value(debug: Option<&str>) -> bool {
    let debug = debug.unwrap_or("0");
    debug != "0" && debug != "false" && debug != "none"
}

/// Ensure that the given executable runs
///
/// This allows for raising errors that point to linker failures
/// as --help should always work
pub(crate) fn check_executable_help(executable: &Path) -> anyhow::Result<()> {
    let output = Command::new(executable)
        .arg("--help")
        // Binaries should work without environment and this prevents
        // LD_LIBRARY_PATH from causing different Qt version clashes
        .env_clear()
        .output()
        .map_err(|err| {
            anyhow::anyhow!(
                "{} process failed to complete: '{}'",
                executable.display(),
                err
            )
        })?;
    if !output.status.success() {
        return Err(anyhow::anyhow!(
            "{} unexpectedly exited a non-zero status code: '{:#?}'",
            executable.display(),
            output
        ));
    }

    Ok(())
}

/// Whether apple is the current target
pub(crate) fn is_apple_target() -> bool {
    // TODO: should CARGO_CFG_* be used here instead?
    std::env::var("TARGET")
        .map(|target| target.contains("apple"))
        .unwrap_or_else(|_| false)
}

/// Whether windows is the current target
pub(crate) fn is_windows_target() -> bool {
    // TODO: should CARGO_CFG_* be used here instead?
    std::env::var("TARGET")
        .map(|target| target.contains("windows"))
        .unwrap_or_else(|_| false)
}

/// Whether emscripten is the current target
pub(crate) fn is_emscripten_target() -> bool {
    std::env::var("CARGO_CFG_TARGET_OS") == Ok("emscripten".to_owned())
}

/// Tests whether a file is an object file to be linked.
pub(crate) fn is_object_file(path: &std::path::Path) -> bool {
    let Some(ext_os) = path.extension() else {
        return false;
    };
    let Some(ext) = ext_os.to_str() else {
        return false;
    };
    ext == "o" || ext == "obj"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_builds_are_no_debug_builds() {
        // What Cargo passes to build scripts with and without debug info.
        assert!(is_debug_value(Some("true")));
        assert!(!is_debug_value(Some("false")));
        // The values of the `debug` setting of a profile that mean no debug info.
        assert!(!is_debug_value(Some("0")));
        assert!(!is_debug_value(Some("none")));
        assert!(!is_debug_value(None));
    }
}
