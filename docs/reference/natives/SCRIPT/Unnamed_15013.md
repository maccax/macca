---
name: Unnamed_15013
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# Unnamed_15013

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Finds a definition and subentry by code and copies its 32-bit values into a managed array.

```lua
Unnamed_15013(recordCode: uint32, entryCode: uint32, valuesOut: managed array): boolean
```

## Parameters

- `recordCode` (uint32): Code identifying the requested record.
- `entryCode` (uint32): Key of the entry in the selected collection.
- `valuesOut` (managed array): Live destination collection that receives the selected values.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_15013` is a placeholder. An idea? Open an issue.
