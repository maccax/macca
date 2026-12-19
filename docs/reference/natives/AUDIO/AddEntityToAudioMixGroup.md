---
name: AddEntityToAudioMixGroup
kind: native
category: AUDIO
status: stable
confidence: strong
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

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddEntityToAudioMixGroup(PlayerPedId(), mixGroupHash, 1.0)
```

See also: RemoveEntityFromAudioMixGroup
