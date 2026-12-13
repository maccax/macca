---
name: PlayAmbientSpeechFromPositionNative
kind: native
category: AUDIO
status: experimental
confidence: guess
---

# PlayAmbientSpeechFromPositionNative

Requests ambient speech at a world position using a speech descriptor.

```lua
PlayAmbientSpeechFromPositionNative(position: vector3, speechRecord: speech descriptor): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `speechRecord` (speech descriptor): Game-managed speech descriptor. Contains nested speech data. Its full layout is unresolved.

## Returns

True when the speech request is accepted, otherwise false.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: PlayPedAmbientSpeechNative, CreateNewScriptedPedAmbientSpeech, PlaySoundFromScriptedPedAmbientSpeech
