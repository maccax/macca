---
name: FindItemDefinitionTagIndex
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# FindItemDefinitionTagIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Finds a matching tag. Writes its index in the supplied list or -1 on failure.

```lua
FindItemDefinitionTagIndex(itemKey: Hash, tags: bytes[16], option: integer): (boolean, integer)
```

## Parameters

- `itemKey` (Hash): Item database key.
- `tags` (bytes[16]): View of the list of contiguous 32-bit tag hashes.
- `option` (integer): Use 0 as in observed calls.

## Returns

- `result` (boolean): Finds a matching tag. Writes its index in the supplied list or -1 on failure.
- `indexOut` (integer): Zero-based position in the supplied list.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- itemKey: item database key
-- tags: view of the list of contiguous 32-bit tag hashes
-- option: use 0 as in observed calls
print(FindItemDefinitionTagIndex(itemKey, tags, option))
```
