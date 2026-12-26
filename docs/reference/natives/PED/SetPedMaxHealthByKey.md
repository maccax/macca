---
name: SetPedMaxHealthByKey
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedMaxHealthByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adjusts the maximum for one entry in the ped's health profile.

```lua
SetPedMaxHealthByKey(ped: Ped, maximum: number, healthKey: Hash): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `maximum` (number): Requested positive maximum health for this entry.
- `healthKey` (Hash): Existing key in the health profile, matched by equality.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPedMaxHealthByKey(ped, maximum, healthKey)
```
