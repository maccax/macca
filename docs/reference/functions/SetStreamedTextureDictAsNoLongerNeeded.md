---
name: SetStreamedTextureDictAsNoLongerNeeded
kind: function
category: GRAPHICS
status: stable
confidence: strong
---

# SetStreamedTextureDictAsNoLongerNeeded

Lets go of a texture dictionary.

```lua
SetStreamedTextureDictAsNoLongerNeeded(name: string): void
```

## Parameters

- `name` (string): The name.

## Returns

No return value.

## Notes

Client only. The name is one of the game. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetStreamedTextureDictAsNoLongerNeeded('my_txd')
```

See also: HasStreamedTextureDictLoaded, RequestStreamedTxd
