// SPDX-FileCopyrightText: 2023 Klarälvdalens Datakonsult AB, a KDAB Group company <info@kdab.com>
// SPDX-FileContributor: Andrew Hayzen <andrew.hayzen@kdab.com>
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_with_qml_module(
        None,
        QmlModule::new("com.kdab.cxx_qt.demo").qml_file("../../qml/main.qml"),
    )
    .files(["src/main_object.rs"])
    .build();
}
