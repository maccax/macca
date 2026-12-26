---
name: RemoveVehicleGeneratorsInRegion
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# RemoveVehicleGeneratorsInRegion

Removes vehicle generators associated with the specified region.

```lua
RemoveVehicleGeneratorsInRegion(regionHash: Hash): void
```

## Parameters

- `regionHash` (Hash): Name or hash of an existing generator region.

## Returns

No return value.

## Notes

Client only. How long the regional removal lasts is not confirmed yet.

## Example

```lua
local function apply(regionHash)
    RemoveVehicleGeneratorsInRegion(regionHash)
end
```

See also: SetAllVehicleGeneratorsActiveInArea, SetAllVehicleGeneratorsActive
