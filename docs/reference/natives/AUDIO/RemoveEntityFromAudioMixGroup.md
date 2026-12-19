---
name: RemoveEntityFromAudioMixGroup
kind: native
category: AUDIO
status: stable
confidence: strong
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

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveEntityFromAudioMixGroup(PlayerPedId(), 1.0)
```

See also: AddEntityToAudioMixGroup
