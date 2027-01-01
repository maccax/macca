---
name: SetPlayerVoiceCall
kind: function
category: VOICE
status: stable
confidence: verified
---

# SetPlayerVoiceCall

Puts a player in a call: all those of the same call hear each other, like on a phone.

```lua
SetPlayerVoiceCall(player: integer|string, call: (number|string)?): boolean
```

## Parameters

- `player` (integer or string): ID of the player on the server.
- `call` (number or string): The call, a number or a name of yours. Without it: they hang up.

## Returns

- `done` (boolean): false: the player is not connected, or this server has no voice chat.

## Notes

Server only. Needs the voice chat of Macca: `setr voice_enabled 1`. Without it, false, and the server console says so. One call per player. They talk with their normal key, and are still heard by those near them. What a resource decided goes away with it: decide it again when it starts.

## Example

```lua
-- server: without a call, SetPlayerVoiceCall hangs up
local function HangUp(a, b)
    SetPlayerVoiceCall(a)
    SetPlayerVoiceCall(b)
end

-- server: two players on the phone; to be called once both have accepted
local function Call(a, b)
    local id = ('%d-%d'):format(a, b)
    if SetPlayerVoiceCall(a, id) and SetPlayerVoiceCall(b, id) then return true end
    HangUp(a, b) -- one of them has just left
    return false
end
```

See also: AddPlayerToVoiceChannel, SetPlayerVoiceMuted
