---
name: GetPlayerTargetVehicle
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetPlayerTargetVehicle

Looks for a vehicle among the player's targets. Writes its handle only when an eligible vehicle is found.

```lua
GetPlayerTargetVehicle(player: uint32): (boolean, Vehicle)
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.

## Returns

- `result` (boolean): Looks for a vehicle among the player's targets. Writes its handle only when an eligible vehicle is found.
- `vehicleOut` (Vehicle): Receives the targeted vehicle on success.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, vehicleOut = GetPlayerTargetVehicle(0)
print(result, vehicleOut)
```
