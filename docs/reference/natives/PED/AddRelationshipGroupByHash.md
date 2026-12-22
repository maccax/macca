---
name: AddRelationshipGroupByHash
kind: native
category: PED
status: experimental
confidence: strong
---

# AddRelationshipGroupByHash

Creates or finds a relationship group by hash and reports whether registration succeeded.

```lua
AddRelationshipGroupByHash(groupHash: Hash): (boolean, integer)
```

## Parameters

- `groupHash` (Hash): Nonzero relationship group hash.

## Returns

- `result` (boolean): Creates or finds a relationship group by hash and reports whether registration succeeded.
- `groupOut` (integer): Four writable bytes for the registered handle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddRelationshipGroupByHash(groupHash)
```
