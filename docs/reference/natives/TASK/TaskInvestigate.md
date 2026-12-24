---
name: TaskInvestigate
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskInvestigate

Directs the ped to investigate the specified target.

```lua
TaskInvestigate(ped: Ped, position: vector3, investigationFlags: uint32): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `investigationFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed. Observed values include 72.

## Returns

No return value.

## Notes

Client only. The investigation target can be a world position. The apparent duration supplied by one caller is ignored on this build. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskInvestigate(PlayerPedId(), GetEntityCoords(PlayerPedId()), 72)
```
