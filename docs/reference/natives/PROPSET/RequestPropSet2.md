---
name: RequestPropSet2
kind: native
category: PROPSET
status: stable
confidence: verified
---

# RequestPropSet2

Asks for a load of the game, before AddPropSetForVehicle.

```lua
RequestPropSet2(propSetKey: Hash): boolean
```

## Parameters

- `propSetKey` (Hash): 32-bit identifier of a prop-set definition.

## Returns

Boolean request result. Use HasPropSetLoaded2 to check readiness.

## Notes

Client only. Seen in game on 24 and 25/12/2026: it comes in 0.1 to 3 seconds. A name the game does not have never comes: give up after a few seconds.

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

See also: HasPropSetLoaded2, AddPropSetForVehicle
