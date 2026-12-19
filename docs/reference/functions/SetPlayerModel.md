---
name: SetPlayerModel
kind: function
category: PLAYER
status: stable
confidence: verified
---

# SetPlayerModel

Turns the player into a new ped of this model, at the same place or in the same seat.

```lua
SetPlayerModel(player: integer, model: Hash): boolean
```

## Parameters

- `player` (integer): Accepted for compatibility. The local player is always used.
- `model` (Hash): Model name, or its hash (GetHashKey). A ped.

## Returns

true on success, false on failure (the reason in the F8 console).

## Notes

Client only, in a thread (CreateThread): it takes a few frames. PlayerPedId() changes, the old ped is removed, with its weapons and clothes. The state of the player (LocalPlayer.state) stays.

## Example

```lua
CreateThread(function()
    if SetPlayerModel(PlayerId(), "cs_noah") then
        local ped = PlayerPedId() -- a new ped: read it again
        SetEntityHealth(ped, 200)
    end
end)
```

See also: ChangePlayerPed, PlayerPedId, CreatePed, SetPedOutfit
