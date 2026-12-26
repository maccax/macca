---
name: GiveLoadout
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# GiveLoadout

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a loadout assignment to the owning game script. The immediate result identifies the pending task.

```lua
GiveLoadout(ped: Ped, loadoutHash: Hash, loadoutType: Hash, taskToken: uint32): int64
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `loadoutHash` (Hash): Name or hash of a registered character loadout.
- `loadoutType` (Hash): Category key of the loadout. The known call uses "LoadOut".
- `taskToken` (uint32): Owner token obtained for this task type in the active game script.

## Returns

64-bit ID of the loadout task.

## Notes

Requires an active game script that owns this task type. Read the completed result on the owning script.
