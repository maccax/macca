---
name: IsPlayerTalking
kind: function
category: VOICE
status: stable
confidence: verified
---

# IsPlayerTalking

Tells whether a player is talking, as heard on this PC.

```lua
IsPlayerTalking(player: integer): boolean
```

## Parameters

- `player` (integer): PlayerId() for yourself, or another player, by index or by ID on the server.

## Returns

- `talking` (boolean): true while their voice is heard here.

## Notes

Client only. Needs the voice chat of Macca (`voice_enabled`).

## Example

```lua
if IsPlayerTalking(PlayerId()) then print('You are heard') end
```

See also: GetTalkingPlayers, GetVoiceState
