---
name: GetScriptThreadCode
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetScriptThreadCode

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
