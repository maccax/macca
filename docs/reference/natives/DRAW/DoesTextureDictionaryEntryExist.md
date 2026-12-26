---
name: DoesTextureDictionaryEntryExist
kind: native
category: DRAW
status: experimental
confidence: strong
---

# DoesTextureDictionaryEntryExist

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a texture resource is registered. It may still be loading.

```lua
DoesTextureDictionaryEntryExist(textureKey: int64, selector: integer): boolean
```

## Parameters

- `textureKey` (int64): Texture resource reference.
- `selector` (integer): Selector used for the readiness check.

## Returns

Checks whether a texture resource is registered. It may still be loading.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- textureKey: texture resource reference
-- selector: selector used for the readiness check
print(DoesTextureDictionaryEntryExist(textureKey, selector))
```
