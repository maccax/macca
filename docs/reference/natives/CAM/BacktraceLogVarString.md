---
name: BacktraceLogVarString
kind: native
category: CAM
status: experimental
confidence: strong
---

# BacktraceLogVarString

Appends a managed string to the diagnostic log.

```lua
BacktraceLogVarString(value: int64): void
```

## Parameters

- `value` (int64): Live managed string object.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
BacktraceLogVarString(value)
```
