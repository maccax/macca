---
name: IsLoadSceneLoaded
kind: native
category: STREAMING
status: stable
confidence: strong
---

# IsLoadSceneLoaded

Reports whether the requested scene has finished loading.

```lua
IsLoadSceneLoaded(): boolean
```

## Returns

True if the requested scene has finished loading, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsLoadSceneLoaded())
```
