---
name: GetPerscharInfoHash
kind: native
category: PERSCHAR
status: stable
confidence: verified
---

# GetPerscharInfoHash

Returns the identity hash stored in the persistent-character record.

```lua
GetPerscharInfoHash(perschar: Perschar): Hash
```

## Parameters

- `perschar` (Perschar): Persistent-character record handle returned by a record lookup.

## Returns

The identity hash stored in the persistent-character record.

## Notes

Client only.

## Example

```lua
print(GetPerscharInfoHash(GetPerscharIndexFromPedIndex(PlayerPedId())))
```

See also: GetPerscharPedIndex, GetPerscharIndexFromPedIndex
