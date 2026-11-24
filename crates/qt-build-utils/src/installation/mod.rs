// SPDX-FileCopyrightText: 2025 Klarälvdalens Datakonsult AB, a KDAB Group company <info@kdab.com>
// SPDX-FileContributor: Andrew Hayzen <andrew.hayzen@kdab.com>
//
// SPDX-License-Identifier: MIT OR Apache-2.0

#[cfg(feature = "qmake")]
pub(crate) mod qmake;

#[cfg(feature = "qt_minimal")]
pub(crate) mod qt_minimal;

mod shared;

use semver::Version;
use std::{collections::BTreeSet, path::PathBuf};

use crate::QtTool;

/// A Qt Installation that can be used by cxx-qt-build to run Qt related tasks
///
/// Note that it is the responsbility of the QtInstallation implementation
/// to print any cargo::rerun-if-changed lines
pub trait QtInstallation {
    /// Return the framework paths for Qt
    ///
    /// This is intended to be passed to whichever tool you are using to invoke the C++ compiler.
    fn framework_paths(&self, qt_modules: &BTreeSet<String>) -> Vec<PathBuf>;
    /// Return the include paths for Qt, including Qt module subdirectories.
    ///
    /// This is intended to be passed to whichever tool you are using to invoke the C++ compiler.
    fn include_paths(&self, qt_modules: &BTreeSet<String>) -> Vec<PathBuf>;
    /// Configure Cargo to link to the given Qt modules
    /// The returned object files must be linked separately with [cc::Build::objects]
    /// until Cargo/rustc have a stable interface to link object files.
    fn link_modules(&self, qt_modules: &BTreeSet<String>) -> BTreeSet<PathBuf>;
    /// Configure Cargo to link Qt's plugins if Qt was built statically.
    /// The returned object files must be linked separately with [cc::Build::objects]
    /// until Cargo/rustc have a stable interface to link object files. Also,
    /// the [cc::Build] must have `builder.link_lib_modifier("+whole-archive")` called on it
    /// or the static initializers for plugins will not get linked.
    fn link_plugins(&self) -> BTreeSet<PathBuf>;
    /// Find the path to a given Qt tool for the Qt installation
    fn try_find_tool(&self, tool: QtTool) -> anyhow::Result<PathBuf>;
    /// Version of the detected Qt installation
    fn version(&self) -> Version;
}
