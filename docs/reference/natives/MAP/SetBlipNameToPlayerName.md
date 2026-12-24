---
name: SetBlipNameToPlayerName
kind: native
category: MAP
status: stable
confidence: verified
---

# SetBlipNameToPlayerName

Uses the designated player's display name as the marker label.

```lua
SetBlipNameToPlayerName(blip: integer, playerIndex: uint32): void
```

## Parameters

- `blip` (integer): Handle of a map marker, as returned when a marker is created.
- `playerIndex` (uint32): Player number used for the displayed name. Only the low byte is consumed.

## Returns

No return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
SetBlipNameToPlayerName(blip, PlayerId())
```
