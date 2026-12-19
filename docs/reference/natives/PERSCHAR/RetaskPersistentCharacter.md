---
name: RetaskPersistentCharacter
kind: native
category: PERSCHAR
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RetaskPersistentCharacter(perschar)
```

See also: GetPerscharPedIndex
