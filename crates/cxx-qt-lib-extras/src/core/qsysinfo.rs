// SPDX-FileCopyrightText: 2026 jedace07
// SPDX-License-Identifier: MIT OR Apache-2.0

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!(<QtCore/QSysInfo>);
        /// Provides information about the system running the application.
        ///
        /// Qt Documentation: [QSysInfo](https://doc.qt.io/qt/qsysinfo.html#details)
        type QSysInfo;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        /// Returns the CPU architecture reported by the operating system.
        ///
        /// This may differ from the architecture Qt was built for.
        #[Self = "QSysInfo"]
        #[rust_name = "current_cpu_architecture"]
        fn currentCpuArchitecture() -> QString;

        /// Returns a human-readable name for the operating system.
        ///
        /// The format may change between Qt versions, so use it only for display.
        #[Self = "QSysInfo"]
        #[rust_name = "pretty_product_name"]
        fn prettyProductName() -> QString;
    }
}

pub use ffi::QSysInfo;

#[cfg(test)]
mod tests {
    use crate::QSysInfo;

    #[test]
    fn current_cpu_architecture() {
        assert!(!QSysInfo::current_cpu_architecture().is_empty());
    }

    #[test]
    fn pretty_product_name() {
        assert!(!QSysInfo::pretty_product_name().is_empty());
    }
}
