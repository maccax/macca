---
name: GetLastDrivenVehicle
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetLastDrivenVehicle

Returns the player's current vehicle, including as a passenger, or the last recorded vehicle. Returns zero if neither is available.

```lua
GetLastDrivenVehicle(): Vehicle
```

## Returns

The last driven vehicle reference.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetLastDrivenVehicle())
```
