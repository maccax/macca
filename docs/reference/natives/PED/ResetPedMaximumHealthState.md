---
name: ResetPedMaximumHealthState
kind: native
category: PED
status: stable
confidence: strong
---

# ResetPedMaximumHealthState

Restores the highest allowed health severity to 6.

```lua
ResetPedMaximumHealthState(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetPedMaximumHealthState(PlayerPedId())
```
