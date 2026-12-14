// SPDX-FileCopyrightText: 2022 Klarälvdalens Datakonsult AB, a KDAB Group company <info@kdab.com>
// SPDX-FileContributor: Be Wilson <be.wilson@kdab.com>
//
// SPDX-License-Identifier: MIT OR Apache-2.0

// ANCHOR: book_cargo_executable_build_rs
use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_with_qml_module(
        None,
        QmlModule::new("com.kdab.cxx_qt.demo").qml_file("qml/main.qml"),
    )
    .files(["src/cxxqt_object.rs"])
    .build();
}
// ANCHOR_END: book_cargo_executable_build_rs
