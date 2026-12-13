---
name: TaskCombatHatedTargets
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskCombatHatedTargets

Assigns a combat task against hostile targets within a search area.

```lua
TaskCombatHatedTargets(ped: Ped, searchData: bytes[16], radius: number, combatFlags: uint32, mode: integer, optionA: integer, optionB: integer, combatTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `searchData` (bytes[16]): Inline 16-byte record. Field meanings and initialisation requirements are only partly known.
- `radius` (number): Radius of the relevant area in world distance units.
- `combatFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `optionA` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `optionB` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `combatTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use.

## Example

```lua
-- TaskCombatHatedTargets requires a verified, initialised record.
```
