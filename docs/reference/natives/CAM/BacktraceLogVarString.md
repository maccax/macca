---
name: BacktraceLogVarString
kind: native
category: CAM
status: experimental
confidence: strong
---

# BacktraceLogVarString

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
