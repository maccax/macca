---
name: BacktraceLogValueFloat
kind: native
category: PED
status: stable
confidence: verified
---

# BacktraceLogValueFloat

Appends a decimal number followed by a semicolon to the diagnostic log.

```lua
BacktraceLogValueFloat(diagnosticValue: number): void
```

## Parameters

- `diagnosticValue` (number): Finite floating-point value to log.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
BacktraceLogValueFloat(1.0)
```
