---
name: Unnamed_13851
kind: native
category: AUDIO
status: experimental
confidence: guess
---

# Unnamed_13851

Submits speech data for the ped. The mode accepts 0 to 3 and the variant accepts -1 through 7. A non-null managed descriptor supplies additional speech data.

```lua
Unnamed_13851(ped: Ped, code: integer, speechData: managed reference, mode: integer, variant: integer, option: integer): void
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `code` (integer): Signed 32-bit integer in position 2. Its exact role is unresolved.
- `speechData` (managed reference): Managed, optional speech descriptor. A non-null value must reference a valid object.
- `mode` (integer): Processing mode. The full mapping is unconfirmed.
- `variant` (integer): Variant selector. The description lists known special cases.
- `option` (integer): Signed 32-bit integer in position 6. Its exact role is unresolved.

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_13851` is a placeholder. An idea? Open an issue.
