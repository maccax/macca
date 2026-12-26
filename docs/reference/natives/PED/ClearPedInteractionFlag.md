---
name: ClearPedInteractionFlag
kind: native
category: PED
status: stable
confidence: strong
---

# ClearPedInteractionFlag

Clears one interaction option on the ped.

```lua
ClearPedInteractionFlag(ped: Ped, interactionIndex: uint32): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `interactionIndex` (uint32): Known interaction index from 0 to 127.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPedInteractionFlag(PlayerPedId(), 0)
```
