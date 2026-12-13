---
name: Unnamed_14618
kind: native
category: DRAW
status: experimental
confidence: probable
---

# Unnamed_14618

Tests a streamed texture dictionary record. A positive result from the initial check returns false. Otherwise the secondary lookup must succeed and the record must be in state 3.

```lua
Unnamed_14618(recordValue: int64, selector: integer): boolean
```

## Parameters

- `recordValue` (int64): Eight-byte input. Its encoding is unresolved.
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved.

## Returns

Boolean result of the test.

See also: Unnamed_14221

Nobody knows its real name yet: `Unnamed_14618` is a placeholder. An idea? Open an issue.
