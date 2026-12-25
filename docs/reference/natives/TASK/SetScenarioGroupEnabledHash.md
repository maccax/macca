---
name: SetScenarioGroupEnabledHash
kind: native
category: TASK
status: stable
confidence: strong
---

# SetScenarioGroupEnabledHash

Enables or disables a scenario group by name or hash: the people and vehicles that give life to a place (a club, a vehicle park, stands). To see them at once, follow it with InstantlyFillPedPopulation.

```lua
SetScenarioGroupEnabledHash(groupHash: Hash, enabled: boolean): void
```

## Parameters

- `groupHash` (Hash): Name or hash of the desired group.
- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client only. Seen in game on 25/12/2026, the player on the spot: a vehicle park went from 8 to 125 vehicles with its group; in a club, the group added 8 people to the 43 that InstantlyFillPedPopulation brings alone. Turning a group off does not empty the place: those who are there stay, delete them or walk away. For this player only: call it on every client that must see the place alive.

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

See also: InstantlyFillPedPopulation, IsInstantlyFillPedPopulationFinished, DoesScenarioGroupExistHash, IsScenarioPointActive
