---
name: BacktraceLogValueBool
kind: native
category: PED
status: stable
confidence: verified
---

# BacktraceLogValueBool

Appends zero or one followed by a semicolon to the diagnostic log.

```lua
BacktraceLogValueBool(diagnosticFlag: boolean): void
```

## Parameters

- `diagnosticFlag` (boolean): Boolean value to log.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
BacktraceLogValueBool(true)
```
