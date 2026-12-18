---
name: SetAllVehicleGeneratorsActive
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetAllVehicleGeneratorsActive

Reactivates registered vehicle generator areas.

```lua
SetAllVehicleGeneratorsActive(): void
```

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function restoreAreas()
    SetAllVehicleGeneratorsActive()
end
```

See also: RemoveVehicleGeneratorsInRegion, SetAllVehicleGeneratorsDisabledForVolume
