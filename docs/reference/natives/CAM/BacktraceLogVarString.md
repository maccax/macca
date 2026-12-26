---
name: BacktraceLogVarString
kind: native
category: CAM
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
BacktraceLogVarString(0)
```
