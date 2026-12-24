---
name: DamageObjectFragmentByIndex
kind: native
category: OBJECT
status: stable
confidence: strong
---

# DamageObjectFragmentByIndex

Applies damage to the indexed fragment of the object.

```lua
DamageObjectFragmentByIndex(object: Object, fragmentIndex: integer): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `fragmentIndex` (integer): Zero-based model fragment index, below the model's fragment count. 65535 is excluded.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- only its first piece
local function chip(object)
    DamageObjectFragmentByIndex(object, 0)
end
```
