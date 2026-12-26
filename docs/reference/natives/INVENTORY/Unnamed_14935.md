---
name: Unnamed_14935
kind: native
category: INVENTORY
status: experimental
confidence: guess
---

# Unnamed_14935

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Examines inventory entries matching a structured filter and returns an integer result. The filter's full layout is not known yet.

```lua
Unnamed_14935(inventoryId: uint32, filterData: input buffer): integer
```

## Parameters

- `inventoryId` (uint32): Inventory identifier encoded in 32 bits.
- `filterData` (input buffer): Caller-owned filter record. Its full layout is not known yet.

## Returns

integer value.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_14935` is a placeholder. An idea? Open an issue.
