---
name: UpdateSoundCoord
kind: native
category: AUDIO
status: stable
confidence: verified
---

# UpdateSoundCoord

Moves an existing sound source to the specified coordinates.

```lua
UpdateSoundCoord(soundId: integer, position: vector3): void
```

## Parameters

- `soundId` (integer): Existing sound index from 0 to 99.
- `position` (vector3): World position.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UpdateSoundCoord(0, GetEntityCoords(PlayerPedId()))
```
