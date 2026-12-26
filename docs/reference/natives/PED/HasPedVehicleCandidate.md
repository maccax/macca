---
name: HasPedVehicleCandidate
kind: native
category: PED
status: experimental
confidence: strong
---

# HasPedVehicleCandidate

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a vehicle candidate can be found for this ped using the selected variant.

```lua
HasPedVehicleCandidate(ped: Ped, directOnly: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped in the world.
- `directOnly` (boolean): True uses the base lookup directly.

## Returns

Checks whether a vehicle candidate can be found for this ped using the selected variant.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(HasPedVehicleCandidate(PlayerPedId(), true))
```
