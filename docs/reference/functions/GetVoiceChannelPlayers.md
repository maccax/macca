---
name: GetVoiceChannelPlayers
kind: function
category: VOICE
status: stable
confidence: verified
---

# GetVoiceChannelPlayers

Lists the players who are on a voice channel.

```lua
GetVoiceChannelPlayers(channel: number|string): integer[]
```

## Parameters

- `channel` (number or string): The channel: a number (911, 101.5) or a name ("police"). 911 and "911" are the same one.

## Returns

- `players` (integer[]): Their IDs on the server.

## Notes

Server only.

## Example

```lua
print(('%d officers on the radio'):format(#GetVoiceChannelPlayers(911)))
```

See also: AddPlayerToVoiceChannel, GetPlayerVoiceChannels
