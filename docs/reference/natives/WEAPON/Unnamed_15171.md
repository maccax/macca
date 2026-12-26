---
name: Unnamed_15171
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# Unnamed_15171

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tests an item against the ped's weapon inventory. A missing item or inventory entry yields false.

```lua
Unnamed_15171(ped: Ped, itemGuid: bytes[16]): boolean
```

## Parameters

- `ped` (Ped): Ped whose component is accessed.
- `itemGuid` (bytes[16]): Weapon instance identifier in four 32-bit words.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

Client only.

Nobody knows its real name yet: `Unnamed_15171` is a placeholder. An idea? Open an issue.
