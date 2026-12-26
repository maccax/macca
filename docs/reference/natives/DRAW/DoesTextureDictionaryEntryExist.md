---
name: DoesTextureDictionaryEntryExist
kind: native
category: DRAW
status: stable
confidence: strong
---

# DoesTextureDictionaryEntryExist

Checks whether a texture resource is registered. It may still be loading.

```lua
DoesTextureDictionaryEntryExist(textureKey: int64, selector: integer): boolean
```

## Parameters

- `textureKey` (int64): Texture resource reference.
- `selector` (integer): Selector used for the readiness check.

## Returns

True if the texture resource is registered, even while loading.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesTextureDictionaryEntryExist(0, 0))
```
