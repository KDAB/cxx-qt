// SPDX-FileCopyrightText: 2021 Klarälvdalens Datakonsult AB, a KDAB Group company <info@kdab.com>
// SPDX-FileContributor: Andrew Hayzen <andrew.hayzen@kdab.com>
// SPDX-FileContributor: Gerhard de Clercq <gerhard.declercq@kdab.com>
//
// SPDX-License-Identifier: MIT OR Apache-2.0
use cxx_qt_build::CxxQtBuilder;
use std::collections::BTreeSet;

fn main() {
    CxxQtBuilder::new(BTreeSet::new())
        .file("src/cfgs.rs")
        .file("src/empty.rs")
        .file("src/data.rs")
        .file("src/lints.rs")
        .file("src/lib.rs")
        .file("src/types.rs")
        .file("src/naming.rs")
        .build();
}
