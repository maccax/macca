---
name: RetaskPersistentCharacter
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# RetaskPersistentCharacter

Requests a new task for the world ped attached to a persistent record.

```lua
RetaskPersistentCharacter(perschar: Perschar): void
```

## Parameters

- `perschar` (Perschar): Persistent-character record, obtained by looking up a character definition or converting a ped.

## Returns

No return value.

## Notes

Client only.

See also: GetPerscharPedIndex
