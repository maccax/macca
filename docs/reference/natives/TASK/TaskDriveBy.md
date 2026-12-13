---
name: TaskDriveBy
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskDriveBy

Assigns a drive-by shooting task.

```lua
TaskDriveBy(ped: Ped, targetPed: Ped, targetVehicle: Vehicle, aimPosition: vector3, distance: number, accuracy: integer, firingOption: boolean, firingPattern: Hash): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `targetVehicle` (Vehicle): Other vehicle serving as the target.
- `aimPosition` (vector3): World position used for aiming.
- `distance` (number): Distance requested by the operation, in world distance units.
- `accuracy` (integer): Shooting accuracy setting. Its numeric scale is unconfirmed.
- `firingOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `firingPattern` (Hash): 32-bit firing pattern identifier.

## Returns

No return value.

## Notes

Client only.
