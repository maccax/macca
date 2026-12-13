---
name: Unnamed_15285
kind: native
category: EVENT
status: experimental
confidence: strong
---

# Unnamed_15285

Reads a world event instance into three outputs, one word and two flags. Failure clears all three outputs.

```lua
Unnamed_15285(eventId: bytes[16], state: output pointer, firstFlag: output pointer, secondFlag: output pointer): boolean
```

## Parameters

- `eventId` (bytes[16]): Identifier of the event instance.
- `state` (output pointer): Writable output storage in position 2. Its exact role is unresolved. The observed memory access extends at least 4 bytes from the base.
- `firstFlag` (output pointer): Storage for the first boolean flag. The observed memory access extends at least 1 bytes from the base.
- `secondFlag` (output pointer): Storage for the second boolean flag. The observed memory access extends at least 1 bytes from the base.

## Returns

Boolean. Reads a world event instance into three outputs, one word and two flags.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_15285` is a placeholder. An idea? Open an issue.
