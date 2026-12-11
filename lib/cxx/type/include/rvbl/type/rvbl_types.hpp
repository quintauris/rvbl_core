/*
 * Copyright 2026 Quintauris GmbH
 * Licensed under the Apache License, Version 2.0 (the "License").
 * https://www.apache.org/licenses/LICENSE-2.0
 */

/// = Types Library
/// Quintauris GmbH
///
/// Implements Core types and ABI-related functions.

#pragma once

/// == <types.hpp>

#include "rvbl/compiler/rvbl_compiler.hpp"

namespace rvbl
{

/// === Enumeration `bool_t`
using bool_t = bool;

/// === Type `int8_t`
/// Signed 8-bit integer.
using int8_t = signed char;

/// === Type `int16_t`
/// Signed 16-bit integer.
using int16_t = signed short;

/// === Type `int32_t`
/// Signed 32-bit integer.
using int32_t = signed int;

/// === Type `word_t`
/// Signed integer of the native word size.
using word_t = signed long;

/// === Type `int64_t`
/// Signed 64-bit integer.
using int64_t = signed long long;

/// === Type `uint8_t`
/// Unsigned 8-bit integer.
using uint8_t = unsigned char;

/// === Type `uint16_t`
/// Unsigned 16-bit integer.
using uint16_t = unsigned short;

/// === Type `uint32_t`
/// Unsigned 32-bit integer.
using uint32_t = unsigned int;

/// === Type `uword_t`
/// Unsigned integer of the native word size.
using uword_t = unsigned long;

/// === Type `uint64_t`
/// Unsigned 64-bit integer.
using uint64_t = unsigned long long;

/// === Type `pointer_t`
/// Generic pointer type.
using pointer_t = void *;

} // namespace rvbl
