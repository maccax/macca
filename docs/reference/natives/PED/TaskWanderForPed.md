---
name: TaskWanderForPed
kind: native
category: PED
status: experimental
confidence: strong
---

# TaskWanderForPed

Assigns a wander task after resolving the ped reference.

```lua
TaskWanderForPed(ped: Ped, wanderTuning: number, wanderFlags: integer): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `wanderTuning` (number): Wander setting, 40000 observed.
- `wanderFlags` (integer): Wander options.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- wanderFlags: wander options
TaskWanderForPed(PlayerPedId(), 1.0, wanderFlags)
```
