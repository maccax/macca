---
name: Unnamed_14354
kind: native
category: COLLECTABLE
status: experimental
confidence: strong
---

# Unnamed_14354

Looks up a collectible record and copies 16 bytes to the output on success.

```lua
Unnamed_14354(categoryId: integer, itemId: integer, result: output pointer): boolean
```

## Parameters

- `categoryId` (integer): 32-bit integer. Its domain is unconfirmed.
- `itemId` (integer): 32-bit integer. Its domain is unconfirmed.
- `result` (output pointer): Writable caller-owned storage. Its layout must match the operation.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_14354` is a placeholder. An idea? Open an issue.
