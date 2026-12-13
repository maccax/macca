---
name: DeletePed
kind: native
category: PED
status: experimental
confidence: guess
---

# DeletePed

Requests removal of a ped through a writable reference. The engine can clear the caller's reference.

```lua
DeletePed(pedRef: inout<Ped>): void
```

## Parameters

- `pedRef` (inout<Ped>): Writable ped reference. The engine reads the current handle and may clear it.

## Returns

No return value.

## Notes

Native contract only. The Lua binding cannot supply the required writable storage.

## Example

```lua
-- Writable storage is required by DeletePed.
```
