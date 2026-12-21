---
name: PlaySoundFromScriptedPedAmbientSpeech
kind: native
category: AUDIO
status: stable
confidence: strong
---

# PlaySoundFromScriptedPedAmbientSpeech

Plays a scripted ambient speech line created by CreateNewScriptedPedAmbientSpeech, and gives its playback state.

```lua
PlaySoundFromScriptedPedAmbientSpeech(speechId: integer): integer
```

## Parameters

- `speechId` (integer): Identifier of a scripted ambient speech request.

## Returns

Playback state of the line: 1 preparing, 2 playing, 0 over (or no such line).

## Notes

Client only. Seen in game on 18/12/2026: on the line of a main character, 1, then 2 after 1.5 s, then 0 after 3 s; the line is heard.

## Example

```lua
-- A main character, a scripted line: create it, then play it.
local speech = string.pack('<I8I8I4I4i4I4i4I4I4I8I8I4I4BBBBI4I4',
    0, 0, 0x947A61EC, 0x2FE5AF54, 1, 0xA7D938A5, 0, 4, 2, 0, 0, 2, 2, 1, 1, 1, 0, 0, 0)
local id = CreateNewScriptedPedAmbientSpeech(PlayerPedId(), speech)
repeat Wait(500) until PlaySoundFromScriptedPedAmbientSpeech(id) == 0 -- 1 preparing, 2 playing, 0 over
StopScriptedPedAmbientSpeech(id)
```

See also: CreateNewScriptedPedAmbientSpeech, StopScriptedPedAmbientSpeech, PlayPedAmbientSpeechNative
