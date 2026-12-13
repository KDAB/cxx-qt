// clang-format off
// SPDX-FileCopyrightText: 2025 Klarälvdalens Datakonsult AB, a KDAB Group company <info@kdab.com>
// clang-format on
// SPDX-FileContributor: Leon Matthes <leon.matthes@kdab.com>
//
// SPDX-License-Identifier: MIT OR Apache-2.0
#pragma once

#include "core/qstring.h"
#include "rust/cxx.h"

namespace rust::cxxqtlib1 {
#if QT_VERSION >= QT_VERSION_CHECK(6, 5, 0)
bool
qstringEqStr(const QString& lhs, rust::Str rhs);
#endif
}
