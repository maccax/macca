---
name: ScriptThreadIteratorReset
kind: native
category: SCRIPT
status: stable
confidence: verified
---

# ScriptThreadIteratorReset

Resets the game script thread iterator to the beginning.

```lua
ScriptThreadIteratorReset(): void
```

## Returns

No return value.

## Notes

Client only. Reset once, then read successive IDs until the iterator returns 0.

## Example

```lua
ScriptThreadIteratorReset()
local first = ScriptThreadIteratorGetNextThreadId()
print(first)
```

See also: IsThreadActive, ScriptThreadIteratorGetNextThreadId
