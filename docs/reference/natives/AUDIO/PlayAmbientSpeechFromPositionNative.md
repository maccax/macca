---
name: PlayAmbientSpeechFromPositionNative
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# PlayAmbientSpeechFromPositionNative

Requests ambient speech at a world position using a speech descriptor.

```lua
PlayAmbientSpeechFromPositionNative(position: vector3, speechInfo: int64): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `speechInfo` (int64): Speech info.

## Returns

True when the speech request is accepted, otherwise false.

## Notes

Research signature only. This calling convention has no supported Lua binding. Signature revised on 18/12/2026 from the reverse study; the description may predate it.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: PlayPedAmbientSpeechNative, CreateNewScriptedPedAmbientSpeech, PlaySoundFromScriptedPedAmbientSpeech
