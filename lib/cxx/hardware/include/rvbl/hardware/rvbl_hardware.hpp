/*
 * Copyright 2026 Quintauris GmbH
 * Licensed under the Apache License, Version 2.0 (the "License").
 * https://www.apache.org/licenses/LICENSE-2.0
 */

/// = Hardware Access Library
/// Quintauris GmbH
///
/// Implements Hardware Access templates.

#pragma once

/// == <rvbl_hardware.hpp>

#include "rvbl/type/rvbl_types.hpp"
#include <cstddef>

namespace rvbl
{
/// === Type `rvbl::MemoryMappedRegister<T, A>`
///
/// Register mapped at a fixed memory address, accessed through volatile
/// loads and stores.
///
/// ==== Template Parameters
/// `typename T`:: Register word type.
/// `uword_t A`:: Memory address of the register.
template <typename T, uword_t A> struct MemoryMappedRegister
{
    /// ==== Attributes
    ///
    /// `static constexpr size_t size_bytes`:: Size, in bytes, of the register.
    static constexpr size_t size_bytes = sizeof(T);
    /// `static constexpr size_t size_bits`:: Size, in bits, of the register.
    static constexpr size_t size_bits = sizeof(T) * 8;
    /// `static constexpr uword_t address`:: Memory address of the register.
    static constexpr uword_t address = A;
    /// `using word_type`:: Register word type.
    using word_type = T;

    constexpr MemoryMappedRegister() noexcept = default;

    /// ==== Method `load`
    ///
    /// Reads the register value with a volatile load.
    ///
    /// ===== Return Value
    /// `T`:: Register value.
    inline T load(void) const noexcept { return *reinterpret_cast<const volatile T *>(address); }

    /// ==== Method `store`
    ///
    /// Writes the register value with a volatile store.
    ///
    /// ===== Parameters
    /// `const T value`:: Register value to set.
    inline void store(const T value) const noexcept
    {
        *reinterpret_cast<volatile T *>(address) = value;
    }
};

/// === Type `rvbl::RiscvControlStatusRegister<T, O>`
///
/// RISC-V Control and Status Register (CSR), accessed through `csrr` and
/// `csrw` instructions.
///
/// ==== Template Parameters
/// `typename T`:: Register word type.
/// `uword_t O`:: CSR number, encoded as an immediate in the instruction.
template <typename T, uword_t O> struct RiscvControlStatusRegister
{
    /// ==== Attributes
    ///
    /// `static constexpr size_t size_bytes`:: Size, in bytes, of the register.
    static constexpr size_t size_bytes = sizeof(T);
    /// `static constexpr size_t size_bits`:: Size, in bits, of the register.
    static constexpr size_t size_bits = sizeof(T) * 8;
    /// `static constexpr uword_t offset`:: CSR number.
    static constexpr uword_t offset = O;
    /// `using word_type`:: Register word type.
    using word_type = T;

    constexpr RiscvControlStatusRegister() noexcept = default;

    /// ==== Method `load`
    ///
    /// Reads the CSR value using `csrr`.
    ///
    /// ===== Return Value
    /// `T`:: Register value.
    inline T load(void) const noexcept
    {
        word_type value;

        __asm__("csrr %0, %1\n\t" : "=r"(value) : "i"(offset) :);

        return value;
    }

    /// ==== Method `store`
    ///
    /// Writes the CSR value using `csrw`.
    ///
    /// ===== Parameters
    /// `const T value`:: Register value to set.
    inline void store(const T value) const noexcept
    {
        __asm__("csrw %0, %1\n\t" : : "i"(offset), "r"(value) :);
    }
};

/// === Type `rvbl::LoadStoreField<Tf, Tr>`
///
/// Bit field within a register, accessed through read-modify-write
/// operations on the containing register.
///
/// ==== Template Parameters
/// `typename Tf`:: Field value type.
/// `typename Tr`:: Containing register type, providing `word_type`,
/// `load()` and `store()` (e.g. `MemoryMappedRegister` or
/// `RiscvControlStatusRegister`).
template <typename Tf, typename Tr> struct LoadStoreField
{
    /// `using word_type`:: Word type of the containing register.
    using word_type = typename Tr::word_type;

    /// ==== Constructor `LoadStoreField`
    ///
    /// Creates a field descriptor.
    ///
    /// ===== Parameters
    /// `const Tr r`:: Containing register.
    /// `const uword_t position`:: Bit position of the field's least
    /// significant bit.
    /// `const uword_t length`:: Width, in bits, of the field.
    constexpr LoadStoreField(const Tr r, const uword_t position, const uword_t length) noexcept
        : r(r), position(position), length(length)
    {
    }

    /// ==== Method `mask`
    ///
    /// Computes the bit mask covering the field within the register word.
    ///
    /// ===== Return Value
    /// `typename Tr::word_type`:: Mask with the field's bits set to one and
    /// all other bits set to zero.
    inline typename Tr::word_type mask() const noexcept
    {
        const word_type one = static_cast<word_type>(1);

        return ((one << length) - one) << position;
    }

    /// ==== Method `set`
    ///
    /// Sets all bits of the field to one, preserving other register bits.
    inline void set() const noexcept { r.store(r.load() | mask()); }

    /// ==== Method `clear`
    ///
    /// Sets all bits of the field to zero, preserving other register bits.
    inline void clear() const noexcept { r.store(r.load() & ~mask()); }

    /// ==== Method `load`
    ///
    /// Reads the field value from the containing register.
    ///
    /// ===== Return Value
    /// `Tf`:: Field value, shifted down to bit zero.
    inline Tf load() const noexcept { return static_cast<Tf>((r.load() & mask()) >> position); }

    /// ==== Method `store`
    ///
    /// Writes the field value into the containing register.
    ///
    /// ===== Parameters
    /// `const Tf value`:: Field value to set, starting at bit zero.
    inline void store(const Tf value) const noexcept
    {
        r.store((r.load() & ~mask()) | (static_cast<word_type>(value) << position));
    }

    /// `const Tr r`:: Containing register.
    const Tr r;
    /// `const uword_t position`:: Bit position of the field's least
    /// significant bit.
    /// `const uword_t length`:: Width, in bits, of the field.
    const uword_t position, length;
};

/// === Type `rvbl::Addressable`
///
/// Memory-mapped address range within a peripheral.
struct Addressable
{
    /// ==== Constructor `Addressable`
    ///
    /// Creates an address range descriptor.
    ///
    /// ===== Parameters
    /// `const uword_t base`:: Base address of the range.
    /// `const uword_t size`:: Size, in bytes, of the range.
    constexpr Addressable(const uword_t base, const uword_t size) noexcept : base(base), size(size)
    {
    }

    constexpr Addressable(const Addressable &) noexcept = default;

    /// ==== Attributes
    /// `const uword_t base`:: Base address of the range.
    /// `const uword_t size`:: Size, in bytes, of the range.
    const uword_t base, size;

    /// ==== Method `address`
    ///
    /// Returns the base address as a pointer.
    ///
    /// ===== Return Value
    /// `void*`:: Base address of the range.
    void *address() const noexcept { return reinterpret_cast<void *>(base); }
};

/// === Type `rvbl::Peripheral`
///
/// Base type for peripheral definitions.
struct Peripheral
{
};
} // namespace rvbl
