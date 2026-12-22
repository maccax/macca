---
name: ItemDatabaseGetBundleEntry
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# ItemDatabaseGetBundleEntry

Reads a bundle definition entry, its index and two lists of related data. Returns false for an invalid index.

```lua
ItemDatabaseGetBundleEntry(bundleHash: Hash, bundleIndex: integer, reserved: integer = 0): (boolean, bytes[40])
```

## Parameters

- `bundleHash` (Hash): Hash of an existing bundle.
- `bundleIndex` (integer): Zero-based index within this bundle definition.
- `reserved` (integer): Reserved slot, leave at zero.

## Returns

- `result` (boolean): Reads a bundle definition entry, its index and two lists of related data. Returns false for an invalid index.
- `bundleRecord` (bytes[40]): Forty-byte output for record values and two managed lists.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ItemDatabaseGetBundleEntry(bundleHash, bundleIndex)
```
