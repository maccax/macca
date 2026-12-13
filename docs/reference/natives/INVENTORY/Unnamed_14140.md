---
name: Unnamed_14140
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# Unnamed_14140

Checks the type of an inventory transaction record, releases temporary entries and returns an integer result.

```lua
Unnamed_14140(inventoryId: integer, record: pointer): integer
```

## Parameters

- `inventoryId` (integer): 32-bit integer. Its domain is unconfirmed.
- `record` (pointer): Caller-owned storage with the required layout and lifetime.

## Returns

Signed 32-bit result.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_14140` is a placeholder. An idea? Open an issue.
