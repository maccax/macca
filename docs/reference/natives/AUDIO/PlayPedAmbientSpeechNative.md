---
name: PlayPedAmbientSpeechNative
kind: native
category: AUDIO
status: stable
confidence: verified
---

# PlayPedAmbientSpeechNative

Makes a character say a line of the game, with a given voice.

```lua
PlayPedAmbientSpeechNative(ped: Ped, speech: table): boolean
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

True if the line was taken.

## Notes

Client only. Seen in game on 18/12/2026: true and heard with the line code and voice pairs of the game's scripts (Jason 0xD9530DD7 / 0x257E5BAC, Lucia 0x4F245DC9 / 0x2FE5AF54), variant 1, mode 0; false and silent with greet_callout (0xDA68DAB1) and variant -1. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
-- A line of the game's own scripts.
local spoken = PlayPedAmbientSpeechNative(PlayerPedId(), { line = 'buddy_ch1_warning_reply', voice = 'Jason', variant = 1 })
```

See also: CreateNewScriptedPedAmbientSpeech, StopCurrentPlayingSpeech, IsAnySpeechPlaying
