---
name: SetVehicleGeneratorsActiveInVolume
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# SetVehicleGeneratorsActiveInVolume

Enables or disables vehicle generators within a volume.

```lua
SetVehicleGeneratorsActiveInVolume(volume: integer, enabled: boolean, option: boolean): void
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
    SetVehicleGeneratorsActiveInVolume(volume, true, option)
end
```

See also: ReactivateVehicleGeneratorAreas, SetVehicleGeneratorsActiveForRegion
