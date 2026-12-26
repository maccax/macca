---
name: SetPlayerVoiceChannel
kind: function
category: VOICE
status: stable
confidence: verified
---

# SetPlayerVoiceChannel

Chooses the channel the radio key of a player talks on. They keep listening to the others.

```lua
SetPlayerVoiceChannel(player: integer|string, channel: number|string): boolean
```

## Parameters

- `player` (integer or string): ID of the player on the server.
- `channel` (number or string): The channel: a number (911, 101.5) or a name ("police"). 911 and "911" are the same one.

## Returns

- `done` (boolean): false: the player is not on this channel, or may only listen to it.

## Notes

Server only. Needs the voice chat of Macca: `setr voice_enabled 1`. Without it, false, and the server console says so.

## Example

```lua
RegisterNetEvent('radio:channel', function(channel) SetPlayerVoiceChannel(source, channel) end)
```

See also: AddPlayerToVoiceChannel, GetPlayerVoiceChannels
