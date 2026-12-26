---
name: AddPlayerToVoiceChannel
kind: function
category: VOICE
status: stable
confidence: verified
---

# AddPlayerToVoiceChannel

Puts a player on a voice channel, like a radio: they hear those who talk on it, wherever they are on the map.

```lua
AddPlayerToVoiceChannel(player: integer|string, channel: number|string, canTalk: boolean?): boolean
```

## Parameters

- `player` (integer or string): ID of the player on the server.
- `channel` (number or string): The channel: a number (911, 101.5) or a name ("police"). 911 and "911" are the same one.
- `canTalk` (boolean): true by default; false: they only listen.

## Returns

- `done` (boolean): false: the player is not connected, or this server has no voice chat.

## Notes

Server only. Needs the voice chat of Macca: `setr voice_enabled 1`. Without it, false, and the server console says so. They talk on it with their radio key, and are still heard by those near them. Eight channels per player at most. The first channel where they may talk becomes the one of their radio key (SetPlayerVoiceChannel changes it). What a resource decided goes away with it: decide it again when it starts. Nothing in a script or on the server can open the microphone of a player: only their own keys do.

## Example

```lua
-- server: the police radio follows the job
local function Duty(player, on)
    if on then AddPlayerToVoiceChannel(player, 911) else RemovePlayerFromVoiceChannel(player, 911) end
end
```

See also: RemovePlayerFromVoiceChannel, SetPlayerVoiceChannel, GetPlayerVoiceChannels, GetVoiceChannelPlayers
