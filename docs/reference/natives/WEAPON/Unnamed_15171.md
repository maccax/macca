---
name: Unnamed_15171
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# Unnamed_15171

Tests an item against the ped’s weapon inventory. A missing item or inventory entry yields false.

```lua
Unnamed_15171(ped: Ped, itemData: pointer): boolean
```

## Parameters

- `ped` (Ped): Ped whose component is accessed.
- `itemData` (pointer): Caller-owned storage with the required layout and lifetime.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_15171` is a placeholder. An idea? Open an issue.
