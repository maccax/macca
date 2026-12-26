---
name: IsVehicleInPlayerTargetingList
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsVehicleInPlayerTargetingList

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a vehicle is in the player's vehicle targeting list.

```lua
IsVehicleInPlayerTargetingList(playerIndex: uint32, vehicle: Vehicle): boolean
```

## Parameters

- `playerIndex` (uint32): Local player index.
- `vehicle` (Vehicle): Vehicle in the world.

## Returns

Checks whether a vehicle is in the player's vehicle targeting list.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- playerIndex: local player index
print(IsVehicleInPlayerTargetingList(playerIndex, GetVehiclePedIsUsing(PlayerPedId())))
```
