---
name: RemovePlayerFromVoiceChannel
kind: function
category: VOICE
status: stable
confidence: verified
---

# RemovePlayerFromVoiceChannel

Takes a player off a voice channel, or off all of them.

```lua
RemovePlayerFromVoiceChannel(player: integer|string, channel: (number|string)?): boolean
```

## Parameters

- `player` (integer or string): ID of the player on the server.
- `channel` (number or string): The channel. Without it: all of them.

## Returns

- `done` (boolean): false: the player is not connected, or this server has no voice chat.

## Notes

Server only. Needs the voice chat of Macca: `setr voice_enabled 1`. Without it, false, and the server console says so.

## Example

```lua
RegisterNetEvent('radio:drop', function() RemovePlayerFromVoiceChannel(source) end)
```

See also: AddPlayerToVoiceChannel
