---
name: SetPlayerVoiceMuted
kind: function
category: VOICE
status: stable
confidence: verified
---

# SetPlayerVoiceMuted

Silences a player for everyone, near, on the radio and in calls.

```lua
SetPlayerVoiceMuted(player: integer|string, muted: boolean?): boolean
```

## Parameters

- `player` (integer or string): ID of the player on the server.
- `muted` (boolean): true by default: nobody hears them any more. false gives them their voice back.

## Returns

- `done` (boolean): false: the player is not connected, or this server has no voice chat.

## Notes

Server only. Needs the voice chat of Macca: `setr voice_enabled 1`. Without it, false, and the server console says so. When several resources silence the same player, they talk again once the last one stops, or as soon as one of them says false. What a resource decided goes away with it: decide it again when it starts.

## Example

```lua
-- server: the dead do not talk
AddEventHandler('hospital:died', function(player) SetPlayerVoiceMuted(player, true) end)
```

See also: IsPlayerVoiceMuted
