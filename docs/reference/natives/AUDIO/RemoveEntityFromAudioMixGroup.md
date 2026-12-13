---
name: RemoveEntityFromAudioMixGroup
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# RemoveEntityFromAudioMixGroup

Removes the entity from its audio mixing group with the specified fade.

```lua
RemoveEntityFromAudioMixGroup(entity: Entity, fadeOut: number): void
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.
- `fadeOut` (number): Fade duration for the mixing change. Zero requests an immediate transition. Time unit is unconfirmed. Observed examples include 0.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: AddEntityToAudioMixGroup
