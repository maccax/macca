---
name: TryGetGroupDisplayEntryFlags
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# TryGetGroupDisplayEntryFlags

Copies six group display entry flags. Success preserves the two high bits. Failure clears the entire byte.

```lua
TryGetGroupDisplayEntryFlags(value: integer, displayBits: bytes[8]): (boolean, bytes[8])
```

## Parameters

- `value` (integer): Integer value to compare against a control.
- `displayBits` (bytes[8]): Writable byte. The low six flags are replaced and the top two flags are preserved.

## Returns

- `result` (boolean): Copies six group display entry flags. Success preserves the two high bits. Failure clears the entire byte.
- `displayBits` (bytes[8]): Writable byte. The low six flags are replaced and the top two flags are preserved.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetGroupDisplayEntryFlags(value, displayBits)
```
