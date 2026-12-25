---
name: SetScriptGroupOption
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# SetScriptGroupOption

Applies the selected option to a script group.

```lua
SetScriptGroupOption(groupKey: uint32, mode: integer): void
```

## Parameters

- `groupKey` (uint32): Script group key.
- `mode` (integer): Group selector, including observed mode 8.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupKey: script group key
-- mode: group selector, including observed mode 8
SetScriptGroupOption(groupKey, mode)
```
