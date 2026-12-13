---
name: TaskGuardDefensiveArea
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskGuardDefensiveArea

Assigns a defensive-area guard task with an explicit mode.

```lua
TaskGuardDefensiveArea(ped: Ped, mode: integer, areaData: bytes[16], radius: number, guardTuning: number, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `areaData` (bytes[16]): Inline 16-byte record. Field meanings and initialisation requirements are only partly known.
- `radius` (number): Radius of the relevant area in world distance units.
- `guardTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed. Observed values include 10.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include -1.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use.

## Example

```lua
-- TaskGuardDefensiveArea requires a verified, initialised record.
```
