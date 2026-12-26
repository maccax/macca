---
name: GetSavegameOperationStatusByMode
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetSavegameOperationStatusByMode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the status of a save operation for the chosen mode. Code 1 indicates a pending operation and an invalid mode returns 2.

```lua
GetSavegameOperationStatusByMode(mode: uint32): integer
```

## Parameters

- `mode` (uint32): Operation selector, 0 or 1.

## Returns

Reads the status of a save operation for the chosen mode. Code 1 indicates a pending operation and an invalid mode returns 2.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- mode: operation selector, 0 or 1
print(GetSavegameOperationStatusByMode(mode))
```
