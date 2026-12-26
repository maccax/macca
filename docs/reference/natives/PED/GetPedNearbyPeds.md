---
name: GetPedNearbyPeds
kind: native
category: PED
status: experimental
confidence: guess
---

# GetPedNearbyPeds

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Collects nearby peds in a caller-supplied buffer.

```lua
GetPedNearbyPeds(ped: Ped, outPeds: inout<Ped[]>, pedFilter: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `outPeds` (inout<Ped[]>): Writable collection for ped references. Its capacity and storage must be supplied by the caller.
- `pedFilter` (integer): Ped category filter for the search. Seen in the game: 0.

## Returns

No return value.

## Notes

Native contract only. The Lua binding cannot supply the required writable storage.

## Example

```lua
-- Writable storage is required by GetPedNearbyPeds.
```

See also: DoesEntityExist, IsEntityAPed
