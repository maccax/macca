---
name: IsEntityPlayingAnimScene
kind: native
category: ANIMSCENE
status: stable
confidence: strong
---

# IsEntityPlayingAnimScene

Tests whether the entity is playing an animation scene matching the supplied filter.

```lua
IsEntityPlayingAnimScene(entity: Entity, sceneFlags: integer, sceneRef: Entity): boolean
```

## Parameters

- `entity` (Entity): World entity being inspected or acted on. Use a current entity handle.
- `sceneFlags` (integer): For a ped, combine the checks selected by 1, 2, 4, 8 and 16. Use 31 to select all five. Individual check names are not confirmed yet. Examples include 31, 1.
- `sceneRef` (Entity): Optional scene filter. An empty reference accepts any assigned scene. A supplied reference can match the scene or an ancestor. The reference type is provisional.

## Returns

True when the scene test matches.

## Notes

Client only. The target class of the last reference remains provisional. An empty reference is common. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 31: the five checks. 0: any scene.
if IsEntityPlayingAnimScene(PlayerPedId(), 31, 0) then print('in a scene') end
```

See also: SetBreakoutArchetype
