---
name: PlayAmbientSpeechFromPositionNative
kind: native
category: AUDIO
status: stable
confidence: strong
---

# PlayAmbientSpeechFromPositionNative

Says a line of the game from a place, with no character: a loudspeaker, a voice behind a door.

```lua
PlayAmbientSpeechFromPositionNative(position: vector3, speech: table): boolean
```

## Parameters

- `position` (vector3): Where the voice comes from.
- `speech` (table): What to say, and with which voice. Its fields are below. Bytes made with string.pack still work.

### The fields of `speech`

| Field | Type | Without it | Meaning |
|---|---|---|---|
| `line` | name or code | required | The line to say, by its name ('buddy_ch1_warning_reply') or its code. The code is not the one of GetHashKey: give the name. |
| `voice` | name or hash | required | The voice: 0x257E5BAC or 0x2FE5AF54 for the two main characters, or the hash of another. |
| `variant` | integer | -1 | Which recording of that line; -1: the game chooses. |
| `profile` | name or hash | 0xA7D938A5 | How it is said: 'SPEECH_PARAMS_STANDARD', 'SPEECH_PARAMS_FORCE', 'SPEECH_PARAMS_ALLOW_REPEAT', 'SPEECH_PARAMS_FORCE_FRONTEND' (heard everywhere, like a radio) or, without it, 'SPEECH_PARAMS_BEAT'. |
| `mode` | integer | 0 | A setting of the game, 0. |
| `entity` | entity |  | Who it is said to. |

## Returns

True if the line was taken.

## Notes

Client only. Heard in game on 22/12/2026. It comes with no subtitle: the guide shows how to play a line with its own, see Voices and their subtitles. The game refuses a line of the same group said again too soon. Nobody moves the lips: for a character that speaks, use PlayPedAmbientSpeechNative. Only this player hears it.

## Example

```lua
PlayAmbientSpeechFromPositionNative(GetEntityCoords(PlayerPedId()) + vector3(0.0, 5.0, 1.0), { line = 'buddy_ch1_warning_reply', voice = 0x257E5BAC, variant = 1 })
```

See also: PlayPedAmbientSpeechNative, PlayAmbientSpeechOnEntity, StopCurrentPlayingSpeech
