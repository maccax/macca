---
name: IsLoadSceneActive
kind: native
category: STREAMING
status: stable
confidence: strong
---

# IsLoadSceneActive

Reports whether a scene streaming request is active.

```lua
IsLoadSceneActive(): boolean
```

## Returns

True if a scene streaming request is active, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsLoadSceneActive())
```
