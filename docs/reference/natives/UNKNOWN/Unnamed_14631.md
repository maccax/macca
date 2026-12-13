---
name: Unnamed_14631
kind: native
category: UNKNOWN
status: experimental
confidence: guess
---

# Unnamed_14631

Forwards a packed multi-field request containing an indirect argument. The required payload layout remains unresolved.

```lua
Unnamed_14631(firstValue: integer, firstRecord: bytes[16], selector: integer, detail: script reference, secondValue: integer, enabled: boolean, secondRecord: bytes[16], finalValue: integer): void
```

## Parameters

- `firstValue` (integer): 32-bit integer. The valid domain is unresolved.
- `firstRecord` (bytes[16]): Inline payload with unresolved fields.
- `selector` (integer): Selects a variant or field for this operation.
- `detail` (script reference): Memory layout or ownership is unresolved.
- `secondValue` (integer): 32-bit integer. The valid domain is unresolved.
- `enabled` (boolean): True requests the enabled state and false the disabled state.
- `secondRecord` (bytes[16]): Inline payload with unresolved fields.
- `finalValue` (integer): 32-bit integer. The valid domain is unresolved.

## Returns

No return value.

## Notes

A complete Lua binding is unavailable.

Nobody knows its real name yet: `Unnamed_14631` is a placeholder. An idea? Open an issue.
