---
name: GetPerscharIndexFromPedIndex
kind: native
category: PERSCHAR
status: stable
confidence: verified
---

# GetPerscharIndexFromPedIndex

Finds the persistent-character record associated with a world ped.

```lua
GetPerscharIndexFromPedIndex(ped: Ped): Perschar
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

Persistent record handle, or 0 if no record is available.

## Notes

Client only.

## Example

```lua
local record = GetPerscharIndexFromPedIndex(PlayerPedId())
if record ~= 0 then print(GetPerscharInfoHash(record)) end
```

See also: GetPerscharInfoHash, GetPlayerPerscharInfoHash
