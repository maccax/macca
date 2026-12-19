---
name: DeletePed
kind: native
category: PED
status: stable
confidence: verified
---

# DeletePed

Requests removal of the ped and clears the reference if accepted.

```lua
DeletePed(pedRef: Ped): void
```

## Parameters

- `pedRef` (Ped): Ped reference. The engine reads the current handle and may clear it.

## Returns

No return value.

## Notes

Client only. Checked in game on 19/12/2026: the ped is gone.

## Example

```lua
DeletePed(PlayerPedId())
```
