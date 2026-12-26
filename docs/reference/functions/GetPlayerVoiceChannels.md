---
name: GetPlayerVoiceChannels
kind: function
category: VOICE
status: stable
confidence: verified
---

# GetPlayerVoiceChannels

Lists the voice channels of a player.

```lua
GetPlayerVoiceChannels(player: integer|string): table[]
```

## Parameters

- `player` (integer or string): ID of the player on the server.

## Returns

- `channels` (table[]): One table per channel: `channel` (as you gave it), `canTalk`, and `active` for the one of their radio key.

## Notes

Server only.

## Example

```lua
for _, c in ipairs(GetPlayerVoiceChannels(1)) do print(c.channel, c.canTalk, c.active) end
```

See also: AddPlayerToVoiceChannel, GetVoiceChannelPlayers
