---
name: IsNetworkLoadingScene
kind: function
category: NETWORK
status: stable
confidence: strong
---

# IsNetworkLoadingScene

Tells whether a shared scene is loading.

```lua
IsNetworkLoadingScene(): boolean
```

## Returns

Always false.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(IsNetworkLoadingScene())
```

See also: IsLoadSceneLoaded
