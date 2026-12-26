---
name: DoesPedMatchProfileFilter
kind: native
category: PED
status: experimental
confidence: strong
---

# DoesPedMatchProfileFilter

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the ped's profile matches a supplied filter. A first selector other than 0 or 1 returns false.

```lua
DoesPedMatchProfileFilter(ped: Ped, lawFilter: bytes[48]): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `lawFilter` (bytes[48]): Managed profile filter. Three integer selectors and three optional lists of keys.

## Returns

Checks whether the ped's profile matches a supplied filter. A first selector other than 0 or 1 returns false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
DoesPedMatchProfileFilter(ped, lawFilter)
```
