---
name: AddEntityToAudioMixGroup
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# AddEntityToAudioMixGroup

Adds an entity to an audio mixing group using the supplied fade.

```lua
AddEntityToAudioMixGroup(entity: Entity, mixGroupHash: Hash, fadeIn: number): void
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.
- `mixGroupHash` (Hash): Name key for an audio mixing group.
- `fadeIn` (number): Fade duration for the mixing change. Zero requests an immediate transition. Time unit is unconfirmed. Observed examples include 0.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: RemoveEntityFromAudioMixGroup
