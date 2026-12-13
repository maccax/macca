---
name: TaskShootWithWeapon
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskShootWithWeapon

Assigns a shooting task described by the supplied weapon-task data.

```lua
TaskShootWithWeapon(ped: Ped, shootingData: record reference): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `shootingData` (record reference): Prepared data for this action, passed by reference. Its field layout is incomplete.

## Returns

No return value.

## Notes

Client only. No Lua binding for this reference layout. The weapon-task descriptor includes multiple references and option fields. A complete, valid descriptor is required.

## Example

```lua
-- TaskShootWithWeapon requires a typed binding for reference arguments.
```
