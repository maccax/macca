---
name: SetVehicleGeneratorsActiveForRegion
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# SetVehicleGeneratorsActiveForRegion

Enables or disables vehicle generators for a named region.

```lua
SetVehicleGeneratorsActiveForRegion(regionHash: Hash, enabled: boolean, option: boolean = false): void
```

## Parameters

- `regionHash` (Hash): Name or hash of an existing generator region.
- `enabled` (boolean): true enables the stated behaviour, false disables it.
- `option` (boolean): Additional option. Its gameplay effect remains unknown.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function apply(regionHash, option)
    SetVehicleGeneratorsActiveForRegion(regionHash, true, option)
end
```

See also: SetAllVehicleGeneratorsDisabledForVolume, SetAllVehicleGeneratorsActiveInArea
