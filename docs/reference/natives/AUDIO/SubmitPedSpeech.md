---
name: SubmitPedSpeech
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# SubmitPedSpeech

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits speech data for the ped. The mode accepts 0-3 and the variant accepts -1 through 7. A non-null managed descriptor supplies additional speech data.

```lua
SubmitPedSpeech(ped: Ped, speechCode: integer, speechData: int64, mode: integer, variant: integer, option: integer): void
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `speechCode` (integer): Speech code for the ped.
- `speechData` (int64): Managed, optional speech descriptor. A non-null value must reference a valid object.
- `mode` (integer): Speech mode from zero through three.
- `variant` (integer): Variant from minus one through seven.
- `option` (integer): Additional speech request option, effect unknown.

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.
