---
name: LoadSceneStop
kind: native
category: STREAMING
status: stable
confidence: strong
---

# LoadSceneStop

Stops the current scene loading request.

```lua
LoadSceneStop(): void
```

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
LoadSceneStop()
```

See also: LoadSceneStartSphere, LoadSceneStart
