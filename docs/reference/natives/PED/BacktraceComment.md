---
name: BacktraceComment
kind: native
category: PED
status: stable
confidence: strong
---

# BacktraceComment

Appends a comment on its own line in the diagnostic log.

```lua
BacktraceComment(diagnosticText: int64): void
```

## Parameters

- `diagnosticText` (int64): Reference to a valid short managed string with no private data.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
BacktraceComment(0)
```
