---
name: GetItemKeysByDefinition
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# GetItemKeysByDefinition

Lists item records that share the requested definition.

```lua
GetItemKeysByDefinition(key: Hash, results: bytes[8]): bytes[8]
```

## Parameters

- `key` (Hash): 32-bit lookup key.
- `results` (bytes[8]): Writable reference to a possibly null managed array.

## Returns

Lists item records that share the requested definition.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetItemKeysByDefinition(key, results)
```
