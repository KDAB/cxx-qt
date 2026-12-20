// SPDX-FileCopyrightText: 2026 Nicolas Fella <nicolas.fella@gmx.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

use cxx_qt_lib::{unsafe_impl_qflag, QFlags};

#[cxx_qt::bridge()]
mod ffi {

    #[derive(Debug)]
    #[repr(u32)]
    pub enum QStandardPathsStandardLocation {
        DesktopLocation,
        DocumentsLocation,
        FontsLocation,
        ApplicationsLocation,
        MusicLocation,
        MoviesLocation,
        PicturesLocation,
        TempLocation,
        HomeLocation,
        AppLocalDataLocation,
        CacheLocation,
        GenericDataLocation,
        RuntimeLocation,
        ConfigLocation,
        DownloadLocation,
        GenericCacheLocation,
        GenericConfigLocation,
        AppDataLocation,
        AppConfigLocation,
        PublicShareLocation,
        TemplatesLocation,
        StateLocation,
        GenericStateLocation,
    }

    #[derive(Debug)]
    #[repr(u32)]
    pub enum QStandardPathsLocateOption {
        LocateFile = 0x0,
        LocateDirectory = 0x1,
    }

    unsafe extern "C++" {
        include!("cxx-qt-lib-extras/core/qstandardpaths.h");
        type QStandardPaths;
        type QStandardPathsStandardLocation;
        type QStandardPathsLocateOption;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;

        type QStandardPathsLocateOptions = super::QStandardPathsLocateOptions;

        #[Self = "QStandardPaths"]
        #[rust_name = "set_test_mode_enabled"]
        fn setTestModeEnabled(testMode: bool);

        #[Self = "QStandardPaths"]
        #[rust_name = "is_test_mode_enabled"]
        fn isTestModeEnabled() -> bool;

        #[Self = "QStandardPaths"]
        #[rust_name = "writable_location"]
        fn writableLocation(location_type: QStandardPathsStandardLocation) -> QString;

        #[Self = "QStandardPaths"]
        #[rust_name = "standard_locations"]
        fn standardLocations(location_type: QStandardPathsStandardLocation) -> QStringList;

        #[Self = "QStandardPaths"]
        pub fn locate(
            location_type: QStandardPathsStandardLocation,
            file_name: &QString,
            options: QStandardPathsLocateOptions,
        ) -> QString;

        #[Self = "QStandardPaths"]
        #[rust_name = "locate_all"]
        pub fn locateAll(
            location_type: QStandardPathsStandardLocation,
            file_name: &QString,
            options: QStandardPathsLocateOptions,
        ) -> QStringList;

        #[Self = "QStandardPaths"]
        #[rust_name = "display_name"]
        pub fn displayName(location_type: QStandardPathsStandardLocation) -> QString;

        #[Self = "QStandardPaths"]
        #[rust_name = "find_executable"]
        pub fn findExecutable(executable_name: &QString, paths: &QStringList) -> QString;
    }
}

pub use ffi::QStandardPaths;
pub use ffi::QStandardPathsLocateOption;
pub use ffi::QStandardPathsStandardLocation;

impl QStandardPaths {}

pub type QStandardPathsLocateOptions = QFlags<QStandardPathsLocateOption>;

unsafe_impl_qflag!(
    QStandardPathsLocateOption,
    "QStandardPathsLocateOptions",
    u32
);

#[cfg(test)]
mod test {
    use super::*;
    use cxx_qt_lib::{CaseSensitivity, QString, QStringList};

    #[test]
    fn test() {
        QStandardPaths::set_test_mode_enabled(true);

        assert!(QStandardPaths::is_test_mode_enabled());

        assert!(
            QStandardPaths::writable_location(QStandardPathsStandardLocation::HomeLocation)
                .starts_with(&QString::from("/home"), CaseSensitivity::CaseSensitive)
        );

        assert!(
            QStandardPaths::find_executable(&QString::from("ls"), &QStringList::default())
                == QString::from("/usr/bin/ls")
        );
    }
}
