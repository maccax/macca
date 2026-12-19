---
name: TaskClimb
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskClimb

Assigns a climbing task to the ped.

```lua
TaskClimb(ped: Ped): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskClimb(PlayerPedId())
```
