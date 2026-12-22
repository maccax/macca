---
name: GetCollectablePropertyRawValue
kind: native
category: COLLECTABLE
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
GetCollectablePropertyRawValue(collectableHash, property)
```
