---
name: TaskCombatHatedTargets
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskCombatHatedTargets

Assigns a combat task against hostile targets within a search area.

```lua
TaskCombatHatedTargets(ped: Ped, center: vector3, radius: number, durationMs: integer, combatFlags: uint32, combatOption: integer, mode: integer, combatTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `center` (vector3): Likely search center. The zero vector is checked separately.
- `radius` (number): Radius of the relevant area in world distance units.
- `durationMs` (integer): Search duration in milliseconds, converted to seconds.
- `combatFlags` (uint32): Combat mask. Only the low 28 bits are retained.
- `combatOption` (integer): Option combined with the center test. Range unknown.
- `mode` (integer): Additional task selector of unknown effect.
- `combatTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use.
