---
name: StopScriptedPedAmbientSpeech
kind: native
category: AUDIO
status: stable
confidence: strong
---

# StopScriptedPedAmbientSpeech

Stops a scripted ambient speech line created by CreateNewScriptedPedAmbientSpeech.

```lua
StopScriptedPedAmbientSpeech(speechId: uint32): void
```

## Parameters

- `speechId` (uint32): Number returned by CreateNewScriptedPedAmbientSpeech.

## Returns

No return value.

## Notes

Client only. Called on 18/12/2026 without error, after the line had ended: the stop itself is not checked yet. Name chosen by Macca (no known name).

## Example

```lua
-- A main character, a scripted line: create it, then play it.
local speech = string.pack('<I8I8I4I4i4I4i4I4I4I8I8I4I4BBBBI4I4',
    0, 0, 0x947A61EC, 0x2FE5AF54, 1, 0xA7D938A5, 0, 4, 2, 0, 0, 2, 2, 1, 1, 1, 0, 0, 0)
local id = CreateNewScriptedPedAmbientSpeech(PlayerPedId(), speech)
repeat Wait(500) until PlaySoundFromScriptedPedAmbientSpeech(id) == 0 -- 1 preparing, 2 playing, 0 over
StopScriptedPedAmbientSpeech(id)
```

See also: CreateNewScriptedPedAmbientSpeech, PlaySoundFromScriptedPedAmbientSpeech
