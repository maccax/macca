---
name: IsThisModelAHeli
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsThisModelAHeli

Tests whether a model belongs to the helicopter vehicle class.

```lua
IsThisModelAHeli(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

True if a model belongs to the helicopter vehicle class.

## Notes

Client only. Checked in game on 26/12/2026, on the 327 vehicles: buzzard, cargobob, crake, maverick, polmav, seasparrow, supervolito, swift, valkyrie, volatus, and the drones dzy80 and dzy200.

## Example

```lua
print(IsThisModelAHeli('maverick')) -- true
```

See also: IsThisModelAPlane, GetVehicleClass
