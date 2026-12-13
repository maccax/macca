---
name: GetPlayerPed
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerPed

Looks up the local character by player index.

```lua
GetPlayerPed(player: integer): Ped
```

## Parameters

- `player` (integer): Local player index. −1 is accepted by local-player lookups.

## Returns

Local ped for −1 or PlayerId(), otherwise 0.

## Notes

Client only.

## Example

```lua
local ped = GetPlayerPed(-1)
if ped ~= 0 then print(GetEntityHealth(ped)) end
```

See also: PlayerPedId, PlayerId
