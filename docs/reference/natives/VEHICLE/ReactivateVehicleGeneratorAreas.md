---
name: ReactivateVehicleGeneratorAreas
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# ReactivateVehicleGeneratorAreas

Reactivates registered vehicle generator areas.

```lua
ReactivateVehicleGeneratorAreas(): void
```

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function restoreAreas()
    ReactivateVehicleGeneratorAreas()
end
```

See also: RemoveVehicleGeneratorsInRegion, SetVehicleGeneratorsActiveInVolume
