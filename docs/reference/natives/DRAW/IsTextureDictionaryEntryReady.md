---
name: IsTextureDictionaryEntryReady
kind: native
category: DRAW
status: stable
confidence: strong
---

# IsTextureDictionaryEntryReady

Tests a streamed texture dictionary record. A positive result from the initial check returns false. Otherwise the secondary lookup must succeed and the record must be in state 3.

```lua
IsTextureDictionaryEntryReady(recordValue: int64, selector: integer): boolean
```

## Parameters

- `recordValue` (int64): Long value used to locate the texture record.
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved.

## Returns

Boolean result of the test.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsTextureDictionaryEntryReady(0, 0))
```

See also: DoesTextureDictionaryEntryExist
