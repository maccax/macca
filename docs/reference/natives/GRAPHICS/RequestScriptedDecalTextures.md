---
name: RequestScriptedDecalTextures
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# RequestScriptedDecalTextures

Loads a texture used by AddDecal, so that it shows at once.

```lua
RequestScriptedDecalTextures(decalType: Hash): void
```

## Parameters

- `decalType` (Hash): The texture, by its name or its 32-bit hash.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
RequestScriptedDecalTextures('anm_car_wash')
```

See also: AddDecal
