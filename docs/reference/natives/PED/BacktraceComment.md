---
name: BacktraceComment
kind: native
category: PED
status: experimental
confidence: strong
---

# BacktraceComment

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Appends a comment on its own line in the diagnostic log.

```lua
BacktraceComment(diagnosticText: int64): void
```

## Parameters

- `diagnosticText` (int64): Reference to a valid short managed string with no private data.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
BacktraceComment(diagnosticText)
```
