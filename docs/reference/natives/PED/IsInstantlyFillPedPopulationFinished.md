---
name: IsInstantlyFillPedPopulationFinished
kind: native
category: PED
status: stable
confidence: strong
---

# IsInstantlyFillPedPopulationFinished

Checks whether the immediate ped population fill operation has finished.

```lua
IsInstantlyFillPedPopulationFinished(): boolean
```

## Returns

true if the immediate ped population fill operation has finished, otherwise false.

## Notes

Client only. Always give your wait a limit: in game on 25/12/2026, twice out of nine, it did not answer true although the people were there.

## Example

```lua
local GROUP = 0xEAD5E911 -- a park of vehicles; the groups have no public name, only this number
local function wakePlace(group)
    if not DoesScenarioGroupExistHash(group) then return end
    SetScenarioGroupEnabledHash(group, true)
    InstantlyFillPedPopulation()
    local limit = GetGameTimer() + 10000 -- it does not always answer true
    while not IsInstantlyFillPedPopulationFinished() and GetGameTimer() < limit do
        Wait(100)
    end
end
CreateThread(function() wakePlace(GROUP) end)
```

See also: InstantlyFillPedPopulation
