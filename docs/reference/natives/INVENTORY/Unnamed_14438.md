---
name: Unnamed_14438
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# Unnamed_14438

Obtains the world entity corresponding to a validated inventory entry.

```lua
Unnamed_14438(inventoryId: integer, itemData: pointer): Entity
```

## Parameters

- `inventoryId` (integer): 32-bit integer. Its domain is unconfirmed.
- `itemData` (pointer): Caller-owned storage with the required layout and lifetime.

## Returns

An entity reference, or zero for a null reference.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_14438` is a placeholder. An idea? Open an issue.
