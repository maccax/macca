---
name: GetCollectablePropertyRawValue
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectablePropertyRawValue

Copies eight raw bytes from a collectable property. Leaves the output untouched if the lookup fails.

```lua
GetCollectablePropertyRawValue(collectableHash: Hash, property: Hash): (boolean, int64)
```

## Parameters

- `collectableHash` (Hash): Collectable item hash.
- `property` (Hash): Key of a property defined on the target record.

## Returns

- `result` (boolean): Copies eight raw bytes from a collectable property. Leaves the output untouched if the lookup fails.
- `longOut` (int64): Receives eight bytes on success.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, longOut = GetCollectablePropertyRawValue(collectableHash, property)
print(result, longOut)
```
