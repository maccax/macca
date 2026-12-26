---
name: SetVoiceReach
kind: function
category: VOICE
status: stable
confidence: verified
---

# SetVoiceReach

Chooses how far the voice of this player carries: the server gives each reach its distance.

```lua
SetVoiceReach(reach: string): boolean
```

## Parameters

- `reach` (string): `whisper`, `talk` or `shout`.

## Returns

- `done` (boolean): false without voice chat.

## Notes

Client only. Needs the voice chat of Macca (`voice_enabled`). The player still changes it with their own key. Nothing in a script or on the server can open the microphone of a player: only their own keys do.

## Example

```lua
SetVoiceReach('whisper') -- in the cinema
```

See also: GetVoiceState
