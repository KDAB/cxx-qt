// SPDX-FileCopyrightText: 2025 Klarälvdalens Datakonsult AB, a KDAB Group company <info@kdab.com>
// SPDX-FileContributor: Leon Matthes <leon.matthes@kdab.com>
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let qml_module = QmlModule::new("com.kdab.cxx_qt.span_inspector").qml_file("qml/main.qml");
    CxxQtBuilder::new_with_qml_module(["Quick"], qml_module)
        .file("src/inspector.rs")
        .build();
}
