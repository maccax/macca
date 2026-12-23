---
name: SetAllVehicleGeneratorsDisabledForVolume
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# SetAllVehicleGeneratorsDisabledForVolume

Enables or disables vehicle generators within a volume.

```lua
SetAllVehicleGeneratorsDisabledForVolume(volume: integer, enabled: boolean, option: boolean = false): void
```

## Parameters

- `volume` (integer): Integer handle identifying an existing volume.
- `enabled` (boolean): true enables the stated behaviour, false disables it.
- `option` (boolean): Additional option. Its gameplay effect remains unknown.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function apply(volume, option)
    SetAllVehicleGeneratorsDisabledForVolume(volume, true, option)
end
```

See also: SetAllVehicleGeneratorsActive, SetVehicleGeneratorsActiveForRegion
