---
name: Unnamed_14631
kind: native
category: UNKNOWN
status: experimental
confidence: guess
---

# Unnamed_14631

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Forwards a packed multi-field request containing an indirect argument. The required payload layout is not known yet.

```lua
Unnamed_14631(firstValue: integer, firstRecord: bytes[16], selector: integer, detail: script reference, secondValue: integer, enabled: boolean, secondRecord: bytes[16], finalValue: integer): void
```

## Parameters

- `firstValue` (integer): 32-bit integer. Which values are valid is not known yet.
- `firstRecord` (bytes[16]): Inline payload, whose fields are not known yet.
- `selector` (integer): Selects a variant or field for this operation.
- `detail` (script reference): Memory layout or ownership is not known yet.
- `secondValue` (integer): 32-bit integer. Which values are valid is not known yet.
- `enabled` (boolean): True requests the enabled state and false the disabled state.
- `secondRecord` (bytes[16]): Inline payload, whose fields are not known yet.
- `finalValue` (integer): 32-bit integer. Which values are valid is not known yet.

## Returns

No return value.

## Notes

A complete Lua binding is unavailable.

Nobody knows its real name yet: `Unnamed_14631` is a placeholder. An idea? Open an issue.
