---
name: ItemDatabaseGetBundleEntry
kind: native
category: ITEMDATABASE
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, bundleRecord = ItemDatabaseGetBundleEntry(bundleHash, 0)
print(result, bundleRecord)
```
