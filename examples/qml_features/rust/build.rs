// SPDX-FileCopyrightText: 2021 Klarälvdalens Datakonsult AB, a KDAB Group company <info@kdab.com>
// SPDX-FileContributor: Andrew Hayzen <andrew.hayzen@kdab.com>
// SPDX-FileContributor: Gerhard de Clercq <gerhard.declercq@kdab.com>
//
// SPDX-License-Identifier: MIT OR Apache-2.0

// ANCHOR: book_build_rs
use cxx_qt_build::{CxxQtBuilder, QmlModule};
use std::collections::BTreeSet;

fn main() {
    let mut qt_modules = BTreeSet::new();
    qt_modules.insert("Quick".to_owned());
    CxxQtBuilder::new_with_qml_module(
        Some(qt_modules),
        QmlModule::new("com.kdab.cxx_qt.demo")
            .qml_files([
                "../qml/main.qml",
                "../qml/pages/ContainersPage.qml",
                "../qml/pages/CustomBaseClassPage.qml",
                "../qml/pages/CustomParentClassPage.qml",
                "../qml/pages/ExternCxxQtPage.qml",
                "../qml/pages/InvokablesPage.qml",
                "../qml/pages/MultipleQObjectsPage.qml",
                "../qml/pages/NamingPage.qml",
                "../qml/pages/NestedQObjectsPage.qml",
                "../qml/pages/PropertiesPage.qml",
                "../qml/pages/SerialisationPage.qml",
                "../qml/pages/SignalsPage.qml",
                "../qml/pages/SingletonPage.qml",
                "../qml/pages/ThreadingPage.qml",
                "../qml/pages/TypesPage.qml",
            ])
            // Need to depend on QtQuick for QColor to work with qmllint/qmlls
            .depend("QtQuick"),
    )
    .files([
        "src/containers.rs",
        "src/custom_base_class.rs",
        "src/custom_parent_class.rs",
        "src/empty_bridge.rs",
        "src/externcxxqt.rs",
        "src/invokables.rs",
        "src/multiple_qobjects.rs",
        "src/naming.rs",
        "src/nested_qobjects.rs",
        "src/serialisation.rs",
        "src/signals.rs",
        "src/singleton.rs",
        "src/properties.rs",
        "src/threading.rs",
        "src/types.rs",
        "src/uncreatable.rs",
    ])
    // custom_object.cpp/h need to be handled here rather than CMakeLists.txt,
    // otherwise linking cargo tests fails because the symbols from those files are not found.
    .include_dir("../cpp")
    .cpp_files([
        "../cpp/custom_object.cpp",
        "../cpp/external_qobject.cpp",
        "../cpp/custom_object.h",
        "../cpp/external_qobject.h",
    ])
    // Import a Qt resource file
    .qrc("../qml/images/images.qrc")
    // Import an image directly via a .qrc_resoures() call
    .qrc_resources(["../qml/images/red.png"])
    .build();
}
// ANCHOR_END: book_build_rs
