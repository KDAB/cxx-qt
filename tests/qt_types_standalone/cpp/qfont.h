// clang-format off
// SPDX-FileCopyrightText: 2026 Klarälvdalens Datakonsult AB, a KDAB Group company <info@kdab.com>
// clang-format on
// SPDX-FileContributor: Nicolas Fella <nicolas.fella@kdab.com>
//
// SPDX-License-Identifier: MIT OR Apache-2.0
#pragma once

#include <QtGui/QFont>
#include <QtTest/QTest>

#include "qt_types_standalone/src/qfont.cxx.h"

class QFontTest : public QObject
{
  Q_OBJECT

private Q_SLOTS:
  void construct() { const auto d = construct_qfont(); }

  void read()
  {
    const auto f = QFont();
    QVERIFY(read_qfont(f));
  }

  void clone()
  {
    const auto f = QFont(QStringLiteral("Helvetica"));
    const auto g = clone_qfont(f);
    QCOMPARE(f.family(), QStringLiteral("Helvetica"));
  }
};
