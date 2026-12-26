---
name: AppendCategoryKeysForCollection
kind: native
category: OBJECT
status: experimental
confidence: verified
---

# AppendCategoryKeysForCollection

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Appends category keys for either of two supported collections. Keeps existing list entries.

```lua
AppendCategoryKeysForCollection(categoryListKey: Hash, messageList: int64): int64
```

## Parameters

- `categoryListKey` (Hash): Collection key accepted by this command. Two keys are supported.
- `messageList` (int64): Address of an existing managed list reference compatible with the results. New entries are appended.

## Returns

Appends category keys for either of two supported collections. Keeps existing list entries.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AppendCategoryKeysForCollection(categoryListKey, messageList)
```
