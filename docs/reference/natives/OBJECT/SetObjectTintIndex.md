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

Client only. Tried on 2 January 2027 on objects the map places in several colours: 145 out of 155 changed. The ones the game draws in batches (materials named prop_batch...) do not: 2 out of 37.

## Example

```lua
-- another colour of the same object, when it has several
local function paint(object, colour)
    SetObjectTintIndex(object, colour)
end
```

See also: DeleteObject
