---
name: GetPlayerVehicleCandidate
kind: native
category: PED
status: stable
confidence: strong
---

# GetPlayerVehicleCandidate

Returns the vehicle selected for the local player or a null handle.

```lua
GetPlayerVehicleCandidate(allowSearch: boolean, restrictSearch: boolean): Entity
```

## Parameters

- `allowSearch` (boolean): Allows the extra search path when the second option permits it.
- `restrictSearch` (boolean): True disables the extra search, observed true.

## Returns

The vehicle selected for the local player, or a null handle.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPlayerVehicleCandidate(true, true))
```
