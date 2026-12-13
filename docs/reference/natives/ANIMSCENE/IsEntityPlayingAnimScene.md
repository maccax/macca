---
name: IsEntityPlayingAnimScene
kind: native
category: ANIMSCENE
status: experimental
confidence: probable
---

# IsEntityPlayingAnimScene

Tests whether the entity is playing an animation scene matching the supplied filter.

```lua
IsEntityPlayingAnimScene(entity: Entity, sceneFlags: integer, sceneRef: Entity): boolean
```

## Parameters

- `entity` (Entity): World entity being inspected or acted on. Use a current entity handle.
- `sceneFlags` (integer): For a ped, combine the checks selected by 1, 2, 4, 8 and 16. Use 31 to select all five. Individual check names are unconfirmed. Examples: 31, 1.
- `sceneRef` (Entity): Optional scene filter. An empty reference accepts any assigned scene. A supplied reference can match the scene or an ancestor. The reference type is provisional.

## Returns

True when the scene test matches.

## Notes

The target class of the last reference remains provisional. An empty reference is common.

See also: SetBreakoutArchetype
