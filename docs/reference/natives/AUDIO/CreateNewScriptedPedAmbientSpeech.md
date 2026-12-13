---
name: CreateNewScriptedPedAmbientSpeech
kind: native
category: AUDIO
status: experimental
confidence: guess
---

# CreateNewScriptedPedAmbientSpeech

Builds a scripted ambient speech request for a ped and returns a speech identifier.

```lua
CreateNewScriptedPedAmbientSpeech(ped: Ped, speechRecord: speech descriptor): uint32
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `speechRecord` (speech descriptor): Game-managed speech descriptor. Contains nested speech data. Its full layout is unresolved.

## Returns

Unsigned identifier of the prepared speech request.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: PlayPedAmbientSpeechNative, PlaySoundFromScriptedPedAmbientSpeech, PlayAmbientSpeechFromPositionNative
