---
name: ReleasePhotoModeResourcesForPed
kind: native
category: POPULATION
status: experimental
confidence: verified
---

# ReleasePhotoModeResourcesForPed

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Releases photo mode resources associated with the ped. Other peds are not selected.

```lua
ReleasePhotoModeResourcesForPed(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ReleasePhotoModeResourcesForPed(PlayerPedId())
```
