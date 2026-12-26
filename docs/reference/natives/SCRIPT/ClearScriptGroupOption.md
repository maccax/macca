---
name: ClearScriptGroupOption
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# ClearScriptGroupOption

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears the selected script group option.

```lua
ClearScriptGroupOption(groupKey: uint32, mode: integer): void
```

## Parameters

- `groupKey` (uint32): Script group key.
- `mode` (integer): Group mode used when setting the option, including observed mode 8.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupKey: script group key
-- mode: group mode used when setting the option, including observed mode 8
ClearScriptGroupOption(groupKey, mode)
```
