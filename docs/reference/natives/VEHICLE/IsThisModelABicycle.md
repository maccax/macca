---
name: IsThisModelABicycle
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsThisModelABicycle

Tests whether a model belongs to the bicycle vehicle class.

```lua
IsThisModelABicycle(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

True if a model belongs to the bicycle vehicle class.

## Notes

Client only. Checked in game on 26/12/2026, on the 327 vehicles: bmx, cruiser, crusher, erode, lombike, scorcher and tribike. IsThisModelABike answers true for them too: ask this one first.

## Example

```lua
print(IsThisModelABicycle('bmx')) -- true
```

See also: IsThisModelABike, GetVehicleClass
