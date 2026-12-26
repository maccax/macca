---
name: GetVoiceState
kind: function
category: VOICE
status: stable
confidence: verified
---

# GetVoiceState

Tells where the voice chat of this player is: for an indicator of your own.

```lua
GetVoiceState(): table?
```

## Returns

- `state` (table?): nil without voice chat; otherwise `open` (a key of the voice chat is held), `radio` (the one of the radio), `reach`, `metres`, and `microphone`: `running`, `opening`, `resting` (closed until they talk), `forbidden` (Windows forbids it) or `missing`.

## Notes

Client only. Needs the voice chat of Macca (`voice_enabled`).

## Example

```lua
local voice = GetVoiceState()
if voice then print(voice.open and 'talking' or 'silent', voice.reach, voice.metres) end
```

See also: IsPlayerTalking, SetVoiceReach
