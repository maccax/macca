---
name: TaskWanderForPed
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskWanderForPed(PlayerPedId(), 1.0, 0)
```
