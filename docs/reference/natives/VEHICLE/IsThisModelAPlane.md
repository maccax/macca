---
name: IsThisModelAPlane
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsThisModelAPlane

Tests whether a model belongs to the plane vehicle class.

```lua
IsThisModelAPlane(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

True if a model belongs to the plane vehicle class.

## Notes

Client only. Checked in game on 26/12/2026, on the 327 vehicles: 216cstreamer, dodo, duster, duster2, jet, jet2, lazer, mallard, mammatus, nimbus and shamal.

## Example

```lua
print(IsThisModelAPlane('shamal')) -- true
```

See also: IsThisModelAHeli, GetVehicleClass
