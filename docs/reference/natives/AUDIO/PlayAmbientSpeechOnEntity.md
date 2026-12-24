---
name: PlayAmbientSpeechOnEntity
kind: native
category: AUDIO
status: stable
confidence: strong
---

# PlayAmbientSpeechOnEntity

Says a line of the game from an entity: the radio on a table, a car.

```lua
PlayAmbientSpeechOnEntity(entity: Entity, speech: table): boolean
```

## Parameters

- `entity` (Entity): The vehicle, object or character the voice comes from; it follows it.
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

Client only. Heard in game on 22/12/2026, from an object. The voice follows the entity. It comes with no subtitle: the guide shows how to play a line with its own, see Voices and their subtitles. The game refuses a line of the same group said again too soon. Nobody moves the lips: for a character that speaks, use PlayPedAmbientSpeechNative. Only this player hears it. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
-- a voice from the car of the player
PlayAmbientSpeechOnEntity(GetVehiclePedIsUsing(PlayerPedId()), { line = 'buddy_ch1_warning_reply', voice = 'Jason', variant = 1 })
```

See also: PlayPedAmbientSpeechNative, PlayAmbientSpeechFromPositionNative, StopCurrentPlayingSpeech
