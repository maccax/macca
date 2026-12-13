---
name: ScriptThreadIteratorGetNextThreadId
kind: native
category: SCRIPT
status: stable
confidence: verified
---

# ScriptThreadIteratorGetNextThreadId

Advances the iterator through game script threads.

```lua
ScriptThreadIteratorGetNextThreadId(): integer
```

## Returns

The next game script thread ID, or 0 at the end of iteration.

## Notes

Client only. Reset once, then read successive IDs until the iterator returns 0. This iterator is shared; avoid overlapping traversals.

## Example

```lua
ScriptThreadIteratorReset()
local id = ScriptThreadIteratorGetNextThreadId()
while id ~= 0 do
    print(id)
    id = ScriptThreadIteratorGetNextThreadId()
end
```

See also: ScriptThreadIteratorReset, GetHashOfThread
