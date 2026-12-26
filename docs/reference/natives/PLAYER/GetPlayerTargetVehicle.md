---
name: GetPlayerTargetVehicle
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetPlayerTargetVehicle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
local found, car = GetPlayerTargetVehicle(PlayerId())
if found then print(car) end
```
