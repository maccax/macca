---
name: GetPerscharModelName
kind: native
category: PERSCHAR
status: experimental
confidence: verified
---

# GetPerscharModelName

Looks up the 64-bit model identifier associated with a persistent-character definition.

```lua
GetPerscharModelName(characterHash: Hash): int64
```

## Parameters

- `characterHash` (Hash): Identity of a persistent-character definition. GetPerscharInfoHash reads it from a record.

## Returns

64-bit model identifier, or 0 when unavailable.

## Notes

Client only.

See also: SetPerscharSchedule, ResetPerscharSchedule
