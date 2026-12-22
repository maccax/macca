---
name: BacktraceLogNewLine
kind: native
category: PED
status: stable
confidence: verified
---

# BacktraceLogNewLine

Appends a line break to the diagnostic log.

```lua
BacktraceLogNewLine(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
BacktraceLogNewLine()
```
