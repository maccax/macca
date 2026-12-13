---
name: PlayerPedId
kind: native
category: PLAYER
status: stable
confidence: probable
---

# PlayerPedId

Returns the local player's ped handle, or 0 when unavailable.

```lua
PlayerPedId(): Ped
```

## Returns

The local player's ped handle, or 0 when unavailable.

## Notes

Client only. Read this handle again after changing the player character.

## Example

```lua
local ped = PlayerPedId()
if ped ~= 0 then print(GetEntityCoords(ped)) end
```

See also: GetPlayerPed, PlayerId, ChangePlayerPed
