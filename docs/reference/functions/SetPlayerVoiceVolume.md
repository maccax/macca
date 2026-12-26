---
name: SetPlayerVoiceVolume
kind: function
category: VOICE
status: stable
confidence: verified
---

# SetPlayerVoiceVolume

Sets how loud this player hears another one.

```lua
SetPlayerVoiceVolume(player: integer, volume: number): boolean
```

## Parameters

- `player` (integer): Another player, by index or by ID on the server.
- `volume` (number): 1.0 as it is, 0.0 not to hear them any more, 2.0 at most.

## Returns

- `done` (boolean): false without voice chat, or for yourself.

## Notes

Client only. Needs the voice chat of Macca (`voice_enabled`). For this player only; it lasts until they leave.

## Example

```lua
SetPlayerVoiceVolume(12, 0.0) -- this player does not hear player 12 any more
```

See also: SetPlayerVoiceMuted
