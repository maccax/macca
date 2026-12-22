---
name: IsAnySpeechPlaying
kind: native
category: AUDIO
status: stable
confidence: verified
---

# IsAnySpeechPlaying

Tells whether a ped is speaking, alone or in a conversation.

```lua
IsAnySpeechPlaying(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Number of the ped.

## Returns

true while the ped speaks, otherwise false.

## Notes

Client only. Seen in game on 19/12/2026. A conversation played without a character (SetPositionForNullConvPed, SetEntityForNullConvPed) does not count, even when the voice was given to this ped: ask IsScriptedConversationPlaying (22/12/2026).

## Example

```lua
local ped = PlayerPedId()
while IsAnySpeechPlaying(ped) do Wait(100) end
print('silent')
```

See also: PlayPedAmbientSpeechNative, IsScriptedConversationPlaying
