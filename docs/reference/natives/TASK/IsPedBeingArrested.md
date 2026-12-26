---
name: IsPedBeingArrested
kind: native
category: TASK
status: experimental
confidence: verified
---

# IsPedBeingArrested

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns zero on this build when queried about an arrest in progress.

```lua
IsPedBeingArrested(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

Always false in this build.

## Notes

Client only. The result is always false on this build.
