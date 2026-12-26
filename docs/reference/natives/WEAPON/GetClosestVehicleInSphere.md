---
name: GetClosestVehicleInSphere
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetClosestVehicleInSphere

Finds the nearest eligible vehicle origin within the given radius.

```lua
GetClosestVehicleInSphere(position: vector3, radius: number, modelId: int64, searchFlags: uint32): Entity
```

## Parameters

- `position` (vector3): World point to check.
- `radius` (number): Positive search radius.
- `modelId` (int64): 64-bit model ID, zero for no filter.
- `searchFlags` (uint32): Vehicle search flags.

## Returns

The eligible vehicle whose origin is nearest within the specified radius.

## Notes

Client only. Checked in game on 21/12/2026: with 2 or 70, the empty car parked nearby; nothing with 0, 4 or 64.

## Example

```lua
print(GetClosestVehicleInSphere(GetEntityCoords(PlayerPedId()), 1.0, 0, 0))
```
