---
name: Unnamed_14826
kind: native
category: PAD
status: experimental
confidence: probable
---

# Unnamed_14826

Looks up a record by its 32-bit identifier and returns two adjacent bytes as one unsigned value. A missing record gives zero. The meaning of the two bytes is unknown.

```lua
Unnamed_14826(recordId: integer): uint32
```

## Parameters

- `recordId` (integer): Identifier used to find the record. Observed values (walkandtalk (0x575E9FA4), 1495295997, 253441852, 733298462).

## Returns

An unsigned 16-bit word (0-65535). Returns 0 when the identifier is missing.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_14826` is a placeholder. An idea? Open an issue.
