---
name: CreateNewScriptedPedAmbientSpeech
kind: native
category: AUDIO
status: stable
confidence: verified
---

# CreateNewScriptedPedAmbientSpeech

Creates a scripted speech request from the same object as PlayPedAmbientSpeechNative.

```lua
CreateNewScriptedPedAmbientSpeech(ped: Ped, speech: table): uint32
```

## Parameters

- `ped` (Ped): The speaking character.
- `speech` (table): What to say, and with which voice. Its fields are below. Bytes made with string.pack still work.

### The fields of `speech`

| Field | Type | Without it | Meaning |
|---|---|---|---|
| `line` | name or code | required | The line to say, by its name ('buddy_ch1_warning_reply') or its code. The code is not the one of GetHashKey: give the name. |
| `voice` | name or hash | required | The voice: 'Jason', 'Lucia', or the hash of another. |
| `variant` | integer | -1 | Which recording of that line; -1: the game chooses. |
| `profile` | name or hash | 0xA7D938A5 | How it is said: 'SPEECH_PARAMS_STANDARD', 'SPEECH_PARAMS_FORCE', 'SPEECH_PARAMS_ALLOW_REPEAT', 'SPEECH_PARAMS_FORCE_FRONTEND' (heard everywhere, like a radio) or, without it, 'SPEECH_PARAMS_BEAT'. |
| `mode` | integer | 0 | A setting of the game, 0. |
| `entity` | entity |  | Who it is said to. |

## Returns

The number of the speech request, to follow.

## Notes

Client only. Seen in game on 18/12/2026: returns a speech number (0 for the first); played by PlaySoundFromScriptedPedAmbientSpeech (12573), Lucia's line heard. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
local id = CreateNewScriptedPedAmbientSpeech(PlayerPedId(), { line = 'buddy_ch1_warning_reply', voice = 'Jason', variant = 1 })
-- PlaySoundFromScriptedPedAmbientSpeech (12573, experimental) plays it.
```

See also: PlaySoundFromScriptedPedAmbientSpeech, StopScriptedPedAmbientSpeech, PlayPedAmbientSpeechNative
