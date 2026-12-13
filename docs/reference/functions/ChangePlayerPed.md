---
name: ChangePlayerPed
kind: function
category: PLAYER
status: stable
confidence: verified
---

# ChangePlayerPed

Transfers local control to an existing ped immediately.

```lua
ChangePlayerPed(player: integer, ped: Ped): boolean
```

## Parameters

- `player` (integer): Accepted for compatibility. The local player is always used.
- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

true on success, false on failure.

## Notes

Client only. Check PlayerPedId() after a successful switch.

## Example

```lua
local function switchTo(ped)
    if DoesEntityExist(ped) then return ChangePlayerPed(PlayerId(), ped) end
end
```

See also: PlayerPedId, GetPlayerPed, ChangePlayerToPed
