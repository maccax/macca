---
name: Unnamed_14974
kind: native
category: PED
status: experimental
confidence: guess
---

# Unnamed_14974

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resolves a ped and tests a 64-bit value and selector. An invalid low-halfword identifier gives false.

```lua
Unnamed_14974(inventoryId: integer, value: int64, ped: Ped, selector: integer): boolean
```

## Parameters

- `inventoryId` (integer): Identifies the inventory or entry to resolve.
- `value` (int64): 64-bit value in position 2. What exactly it is for is not known yet.
- `ped` (Ped): Handle of the target ped.
- `selector` (integer): Selects the record to inspect.

## Returns

Boolean. An invalid low-halfword identifier gives false.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_14974` is a placeholder. An idea? Open an issue.
