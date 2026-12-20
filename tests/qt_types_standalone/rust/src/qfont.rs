// SPDX-FileCopyrightText: 2026 Klarälvdalens Datakonsult AB, a KDAB Group company <info@kdab.com>
// SPDX-FileContributor: Nicolas Fella <nicolas.fella@kdab.com>
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use cxx_qt_lib::QFont;

#[cxx::bridge]
mod qdate_cxx {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qfont.h");
        type QFont = cxx_qt_lib::QFont;
    }

    extern "Rust" {
        fn construct_qfont() -> QFont;
        fn read_qfont(d: &QFont) -> bool;
        fn clone_qfont(d: &QFont) -> QFont;
    }
}

fn construct_qfont() -> QFont {
    QFont::default()
}

fn read_qfont(d: &QFont) -> bool {
    !d.bold()
}

fn clone_qfont(d: &QFont) -> QFont {
    d.clone()
}
