---
name: InstantlyFillPedPopulation
kind: native
category: PED
status: stable
confidence: strong
---

# InstantlyFillPedPopulation

Fills the streets and places around the player at once, instead of little by little. Call it after SetScenarioGroupEnabledHash to see a place come to life.

```lua
InstantlyFillPedPopulation(): void
```

## Returns

No return value.

## Notes

Client only. Seen in game on 25/12/2026, the player on the spot: a club went from 26 to 43 people, without any scenario group. The fill takes 0.3 to 9 seconds. For this player only.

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

See also: IsInstantlyFillPedPopulationFinished, SetScenarioGroupEnabledHash
