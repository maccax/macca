---
name: SetObjectTintIndex
kind: native
category: OBJECT
status: stable
confidence: strong
---

# SetObjectTintIndex

Selects a tint variation supported by this object.

```lua
SetObjectTintIndex(object: Object, tintIndex: integer): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `tintIndex` (integer): Zero-based index in this model's tint variations. The upper limit depends on the model.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- another colour of the same object, when it has several
local function paint(object, colour)
    SetObjectTintIndex(object, colour)
end
```

See also: DeleteObject
