// SPDX-FileCopyrightText: 2025 Klarälvdalens Datakonsult AB, a KDAB Group company <info@kdab.com>
// SPDX-FileContributor: Leon Matthes <leon.matthes@kdab.com>
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use cxx_qt_build::{CxxQtBuilder, QmlModule};
use std::collections::BTreeSet;

fn main() {
    let mut qt_modules = BTreeSet::new();
    qt_modules.insert("Quick".to_owned());
    let qml_module = QmlModule::new("com.kdab.cxx_qt.span_inspector").qml_file("qml/main.qml");
    CxxQtBuilder::new_with_qml_module(Some(qt_modules), qml_module)
        .file("src/inspector.rs")
        .build();
}
