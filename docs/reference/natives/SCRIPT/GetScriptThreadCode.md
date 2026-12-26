---
name: GetScriptThreadCode
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetScriptThreadCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the associated thread code after context resolution, or zero if no record is found.

```lua
GetScriptThreadCode(threadId: integer): uint32
```

## Parameters

- `threadId` (integer): Target thread identifier.

## Returns

Returns the associated thread code after context resolution, or zero if no record is found.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- threadId: target thread identifier
print(GetScriptThreadCode(threadId))
```
