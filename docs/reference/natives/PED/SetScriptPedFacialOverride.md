---
name: SetScriptPedFacialOverride
kind: native
category: PED
status: experimental
confidence: strong
---

# SetScriptPedFacialOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets a facial override on the ped on behalf of the active context.

```lua
SetScriptPedFacialOverride(ped: Ped, facialKey: Hash, mode: uint32): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `facialKey` (Hash): Facial setting key recognised by the ped.
- `mode` (uint32): Facial variant selector from 0 to 6.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- facialKey: facial setting key recognised by the ped
-- mode: facial variant selector from 0 to 6
SetScriptPedFacialOverride(PlayerPedId(), facialKey, mode)
```
