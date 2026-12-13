---
name: PlayPedAmbientSpeechNative
kind: native
category: AUDIO
status: experimental
confidence: guess
---

# PlayPedAmbientSpeechNative

Requests an ambient line for the ped using a speech descriptor. Returns whether the request was accepted.

```lua
PlayPedAmbientSpeechNative(ped: Ped, speechRecord: speech descriptor): boolean
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `speechRecord` (speech descriptor): Game-managed speech descriptor. Contains nested speech data. Its full layout is unresolved.

## Returns

True when the speech request is accepted, otherwise false.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: CreateNewScriptedPedAmbientSpeech, PlaySoundFromScriptedPedAmbientSpeech, PlayAmbientSpeechFromPositionNative
