---
name: SetPedInteractionFlagsByCategory
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedInteractionFlagsByCategory

Sets interaction flags for selected categories. A category can cover multiple entries.

```lua
SetPedInteractionFlagsByCategory(ped: Ped, interactionMask: uint32): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `interactionMask` (uint32): Category mask limited to the low 23 bits, from 0 to 8388607.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedInteractionFlagsByCategory(PlayerPedId(), 0)
```
