---
name: Unnamed_14876
kind: native
category: PED
status: experimental
confidence: strong
---

# Unnamed_14876

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets or clears a selected bit. The final option shifts the selected word by one. The set of valid bit indices is not known yet.

```lua
Unnamed_14876(ped: Ped, bitIndex: uint32, enabled: boolean, nextWord: boolean): void
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `bitIndex` (uint32): Selects the bit within the target flags.
- `enabled` (boolean): Switch passed to the operation.
- `nextWord` (boolean): Selects the next storage word when enabled.

## Returns

No return value.

## Notes

Experimental client call.

See also: SetPedGravity, SetPedFallDamageScale

Nobody knows its real name yet: `Unnamed_14876` is a placeholder. An idea? Open an issue.
