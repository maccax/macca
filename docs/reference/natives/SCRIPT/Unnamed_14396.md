---
name: Unnamed_14396
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# Unnamed_14396

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Searches several tagged record types and builds a managed result in caller-owned storage.

```lua
Unnamed_14396(entryId: integer, selector: integer, result: output pointer): boolean
```

## Parameters

- `entryId` (integer): Identifier of the entry to release.
- `selector` (integer): 32-bit integer. Its domain is not confirmed yet.
- `result` (output pointer): Writable caller-owned storage. Its layout must match the operation.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_14396` is a placeholder. An idea? Open an issue.
