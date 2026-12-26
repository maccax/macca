---
name: SetPedMaximumHealthState
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedMaximumHealthState

Sets the highest allowed severity. Values below the current minimum are ignored.

```lua
SetPedMaximumHealthState(ped: Ped, healthState: integer): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `healthState` (integer): Severity from 0 to 6 in game order.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedMaximumHealthState(PlayerPedId(), 0)
```
