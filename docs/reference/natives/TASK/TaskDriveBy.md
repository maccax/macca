---
name: TaskDriveBy
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskDriveBy

Requests fire from a vehicle. Accuracy must be an integer from 0 to 100. Supply at most one target ped or vehicle. With neither, the given point is used.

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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskDriveBy(PlayerPedId(), PlayerPedId(), GetVehiclePedIsUsing(PlayerPedId()), GetEntityCoords(PlayerPedId()), 1.0, 0, true, firingPattern)
```
