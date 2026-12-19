---
name: GetPerscharModelName
kind: native
category: PERSCHAR
status: stable
confidence: verified
---

# GetPerscharModelName

Looks up the 64-bit model identifier associated with a persistent-character definition.

```lua
GetPerscharModelName(characterHash: Hash): Model
```

## Parameters

- `characterHash` (Hash): Identity of a persistent-character definition. GetPerscharInfoHash reads it from a record.

## Returns

The hash of the character's model, like GetHashKey, or 0 when unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPerscharModelName(characterHash))
```

See also: SetPerscharSchedule, ResetPerscharSchedule
