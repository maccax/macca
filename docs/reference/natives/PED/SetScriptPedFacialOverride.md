---
name: SetScriptPedFacialOverride
kind: native
category: PED
status: stable
confidence: strong
---

# SetScriptPedFacialOverride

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptPedFacialOverride(PlayerPedId(), facialKey, 0)
```
