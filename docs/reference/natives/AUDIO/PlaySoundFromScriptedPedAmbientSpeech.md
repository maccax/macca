---
name: PlaySoundFromScriptedPedAmbientSpeech
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# PlaySoundFromScriptedPedAmbientSpeech

Looks up the integer playback result for a scripted ambient speech request. A missing request gives zero.

```lua
PlaySoundFromScriptedPedAmbientSpeech(speechId: integer): integer
```

## Parameters

- `speechId` (integer): Identifier of a scripted ambient speech request.

## Returns

Integer playback code. Zero is returned on a failed lookup.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: PlayPedAmbientSpeechNative, CreateNewScriptedPedAmbientSpeech, PlayAmbientSpeechFromPositionNative
