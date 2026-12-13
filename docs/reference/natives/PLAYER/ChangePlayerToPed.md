---
name: ChangePlayerToPed
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ChangePlayerToPed

Transfers control of the player to the specified ped.

```lua
ChangePlayerToPed(player: uint32, ped: Ped): boolean
```

## Parameters

- `player` (uint32): Local player index. GetPlayerIndex() returns 0 in single-player.
- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

true if control was transferred to the requested ped, otherwise false.

## Notes

Client only.

## Example

```lua
local function takeControl(ped)
    return ChangePlayerToPed(GetPlayerIndex(), ped)
end
```

See also: ChangePlayerPed, CharacterIsSwitching, PlayerPedId
