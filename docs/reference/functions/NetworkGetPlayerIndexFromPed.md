---
name: NetworkGetPlayerIndexFromPed
kind: function
category: PLAYER
status: stable
confidence: verified
---

# NetworkGetPlayerIndexFromPed

Finds which player a character belongs to.

```lua
NetworkGetPlayerIndexFromPed(ped: Ped): integer
```

## Parameters

- `ped` (Ped): The character.

## Returns

The index of the player, or -1 when it is nobody's character.

## Notes

Client only.

## Example

```lua
-- whose character is it?
local function ownerName(ped)
    local player = NetworkGetPlayerIndexFromPed(ped)
    return player ~= -1 and GetPlayerName(player) or nil
end
```

See also: GetActivePlayers, GetPlayerPed
