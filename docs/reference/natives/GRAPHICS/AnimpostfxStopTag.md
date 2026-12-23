---
name: AnimpostfxStopTag
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AnimpostfxStopTag

Stops an effect started by AnimpostfxPlayTag.

```lua
AnimpostfxStopTag(tagHash: Hash): void
```

## Parameters

- `tagHash` (Hash): The effect, by its name or its hash, as given to AnimpostfxPlayTag.

## Returns

No return value.

## Notes

Client only. Seen in game on 23/12/2026: right after AnimpostfxPlayTag, on the same frame, it does nothing; call it on a later frame. AnimpostfxStopAll also stops the effects the game started by itself.

## Example

```lua
AnimpostfxStopTag('Player_HealthLowCritical')
```

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength
