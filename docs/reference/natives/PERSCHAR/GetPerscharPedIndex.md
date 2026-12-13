---
name: GetPerscharPedIndex
kind: native
category: PERSCHAR
status: stable
confidence: verified
---

# GetPerscharPedIndex

Resolves a persistent character back to its current world ped.

```lua
GetPerscharPedIndex(perschar: Perschar): Ped
```

## Parameters

- `perschar` (Perschar): Persistent-character record handle returned by a record lookup.

## Returns

World ped handle, or 0 if the character is not instantiated.

## Notes

Client only.

## Example

```lua
print(GetPerscharPedIndex(GetPerscharIndexFromPedIndex(PlayerPedId())))
```

See also: QueryPerscharIndexFromHash, GetPerscharInfoHash
