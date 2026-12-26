---
name: IsVehicleInPlayerTargetingList
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsVehicleInPlayerTargetingList

Checks whether a vehicle is in the player's vehicle targeting list.

```lua
IsVehicleInPlayerTargetingList(playerIndex: uint32, vehicle: Vehicle): boolean
```

## Parameters

- `playerIndex` (uint32): Local player index.
- `vehicle` (Vehicle): Vehicle in the world.

## Returns

True if the vehicle appears in the player's vehicle targeting list.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleInPlayerTargetingList(0, GetVehiclePedIsUsing(PlayerPedId())))
```
