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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AnimpostfxStopTag('Player_HealthLowCritical')
```

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength
