# nna8v3 (design 2)

(note: this isa will be superseded by the full nna8v3 when finished)

An 8 bit general purpose processor optimized for area and for tapeout at [tinytapeout](https://tinytapeout.com).

# Variants

Variants differ in the peripherals available. Multiple variant tags can be combined. For example nna8v3**us** has both the SPI and UART peripherals.

| variant     | description                                            |
| ----------- | ------------------------------------------------------ |
| nna8v3**s** | Has a user accessible memory mapped SPI port available |
| nna8v3**u** | Has a memory mapped UART available                     |

# Memory

Memory is divided into 256 banks with each 256 bytes of addressable memory for a total of 65K of addressable memory.
The data bank select register (_db_) is used to select on which bank mwr and mrd instructions operate.

All banks are executable. Switching the executing bank can be done using the mpb instruction.

## Memory map

| addr           | size     | function         |
| -------------- | -------- | ---------------- |
| ..0x7FFF       | (0x8000) | Flash (readonly) |
| 0x8000..0x800F | (0x16)   | On chip RAM      |
| 0x8010..0xFEFF | (0xEF)   | RAM              |
| 0xFF00..0xFFFF | (0xFF)   | IO bank          |

> ![NOTE]
> Ranges include both the upper and lower bound

## IO bank

| addr | size   | register | variants    |
| ---- | ------ | -------- | ----------- |
| 0x00 | (0x01) | _pf_     |             |
| 0x01 | (0x01) | _ps_     |             |
| 0x02 | (0x01) | _gi_     |             |
| 0x03 | (0x01) | _go_     |             |
| 0x04 | (0x01) | _rx_     | nna8v3**u** |
| 0x05 | (0x01) | _tx_     | nna8v3**u** |
| 0x06 | (0x01) | _sd_     | nna8v3**s** |
| ..   | -      | unmapped |             |
| 0x11 | (0x01) | _db_     |             |
| 0x12 | (0x01) | _pb_     |             |
| ..   | -      | unmapped |             |
| 0x20 | (0x01) | _pcr_    |             |
| 0x21 | (0x01) | _r0r_    |             |
| ..   | -      | unmapped |             |

See [IO section](#IO) for more information about IO registers

> [!NOTE]
> Data written to unmapped addresses will be lost and reads will always return zero

# Flags

| name | description                                                                                                         |
| ---- | ------------------------------------------------------------------------------------------------------------------- |
| `cf` | Conditional flag. Set by `eq` and `gt` or `*f` instructions, the conditional flag can be used to jump conditionally |

# Interrupts

An interrupt can be triggered by the `brk` instruction or by pulling the INT line low when hardware interrupts are enabled.

When an interrupt is triggered the followed will happen in order.

1. The value of _pc_ and _r0_ will be saved in _pcr_ and _r0r_ respectively
2. The processor will jump to address 0x7F00
3. The processor will enter interrupt mode. While in interrupt mode _pb_ will be shadowed to 0.

> [!IMPORTANT]
> The _r0_ and _pc_ registers are the **only** state that will be restored by the hardware.
> The **user provided interrupt handler** is responsible for restoring all other state when exiting the interrupt.

An `rfi` instruction is used to return from the interrupt. When this instruction is encountered the following will happen:

1. Interrupt mode is exited.
2. _pc_ and _r0_ are restored. This causes a jump to the original address where the interrupt had been fired.

# Registers

Registers are identical to [nna8v2](./nna8v2.md).

> [!NOTE]
> All registers including pc are reset to 0 when the device boots up.

> [!NOTE] **access**
> How the register can be accessed

| name | size | description                                                | access |
| ---- | ---- | ---------------------------------------------------------- | ------ |
| _r0_ | 8    | General purpose, destination for lil and lih instructions. | mov    |
| _r1_ | 8    | General purpose                                            | mov    |
| _r2_ | 8    | General purpose                                            | mov    |
| _r3_ | 8    | General purpose                                            | mov    |
| _pc_ | 8    | Program counter                                            | -      |
| _db_ | 8    | Current bank for mwr and mrd.                              | mdb    |
| _pb_ | 8    | Currently executing bank.                                  | mpb    |

## IO

| name | size | description                     | access | variant     |
| ---- | ---- | ------------------------------- | ------ | ----------- |
| _pf_ | 8    | Peripheral flags                | 0xFF00 |             |
| _ps_ | 8    | Peripheral status               | 0xFF01 |             |
| _gi_ | 8    | General purpose input pins      | 0xFF02 |             |
| _go_ | 8    | General purpose output pins[^1] | 0xFF03 |             |
| _rx_ | 8    | UART RX register                | 0xFF04 | nna8v3**u** |
| _tx_ | 8    | UART TX register                | 0xFF05 | nna8v3**u** |
| _sd_ | 8    | SPI data register               | 0xFF06 | nna8v3**s** |

[^1]: When a peripheral is enabled that uses any of the GPO pins writes to the respective pins will be disabled.

### Peripheral flags

The Peripheral flags register (_pf_) holds which peripherals are enabled

| bit | function                  |
| --- | ------------------------- |
| 1   | UART enable               |
| 2   | SPI enable                |
| 3   | hardware interrupt enable |
| 4   | unused                    |
| 5   | unused                    |
| 6   | unused                    |
| 7   | unused                    |
| 8   | unused                    |

### Peripheral status

The Peripheral status register (_ps_) holds the statuses of the peripherals

| bit | function                                                         |
| --- | ---------------------------------------------------------------- |
| 1   | UART ready. Set to 1 when data is available in the _rx_ register |
| 2   | SPI ready. Set to 1 when data is available in the _sd_ register. |
| 3   | unused                                                           |
| 4   | unused                                                           |
| 5   | unused                                                           |
| 6   | unused                                                           |
| 7   | unused                                                           |
| 8   | unused                                                           |

# Instructions

## Relative jump instructions

`jf{s|c}`, `jb{s|c}`

`⁷010⁵ ⁴dir⁴ ³dist⁰`

```
dir=0: jf, jump dist forward relative to pc
dir=1: jb, jump dist backwards relative to pc

dist: 4 bit unsigned integer representing how far to jump
```

## Absolute jump instruction

`j{s|c}`
