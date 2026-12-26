---
name: SetRemovePedNetworked
kind: native
category: PED
status: experimental
confidence: verified
---

# SetRemovePedNetworked

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Schedules network removal of a ped owned by the caller.

```lua
SetRemovePedNetworked(ped: Ped, delayMs: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `delayMs` (integer): Removal delay in milliseconds. A negative input selects 5000. Other inputs retain the low 16 bits. Seen in the game: 0, 1000, 2000, 5000.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
