---
name: HasPropSetLoaded2
kind: native
category: PROPSET
status: stable
confidence: verified
---

# HasPropSetLoaded2

Says whether a load asked for with RequestPropSet2 is there.

```lua
HasPropSetLoaded2(propSetKey: Hash): boolean
```

## Parameters

- `propSetKey` (Hash): 32-bit identifier of a prop-set definition.

## Returns

True if the requested prop-set definition has loaded.

## Notes

Client only. Seen in game on 24/12/2026: true after half a second to three seconds.

## Example

```lua
-- a load in the bed of a bison, the pickup
local function loaded(pickup)
    CreateThread(function()
        local load = 0xC0A4A113
        RequestPropSet2(load)
        while not HasPropSetLoaded2(load) do Wait(0) end
        AddPropSetForVehicle(pickup, load)
    end)
end
```

See also: RequestPropSet2
