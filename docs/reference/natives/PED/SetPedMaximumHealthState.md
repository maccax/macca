---
name: SetPedMaximumHealthState
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedMaximumHealthState

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- healthState: severity from 0 to 6 in game order
SetPedMaximumHealthState(PlayerPedId(), healthState)
```
