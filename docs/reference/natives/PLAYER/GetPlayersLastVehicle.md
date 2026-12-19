---
name: GetPlayersLastVehicle
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetPlayersLastVehicle

Returns the last vehicle associated with the player.

```lua
GetPlayersLastVehicle(): Vehicle
```

## Returns

Vehicle handle, or 0 if the player has no recorded vehicle.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPlayersLastVehicle())
```
