---
name: HasStreamedTextureDictLoaded
kind: function
category: GRAPHICS
status: stable
confidence: strong
---

# HasStreamedTextureDictLoaded

Tells whether a texture dictionary is loaded.

```lua
HasStreamedTextureDictLoaded(name: string): boolean
```

## Parameters

- `name` (string): The name.

## Returns

true when it is loaded.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
while not HasStreamedTextureDictLoaded('my_txd') do Wait(0) end
```

See also: RequestStreamedTextureDict
