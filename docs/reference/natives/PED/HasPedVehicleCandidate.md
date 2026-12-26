---
name: HasPedVehicleCandidate
kind: native
category: PED
status: stable
confidence: strong
---

# HasPedVehicleCandidate

Checks whether a vehicle candidate can be found for this ped using the selected variant.

```lua
HasPedVehicleCandidate(ped: Ped, directOnly: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped in the world.
- `directOnly` (boolean): True uses the base lookup directly.

## Returns

True if a candidate vehicle exists for this ped under the selected variant.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasPedVehicleCandidate(PlayerPedId(), true))
```
