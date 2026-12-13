---
name: PlayFacialAnim
kind: native
category: PED
status: experimental
confidence: strong
---

# PlayFacialAnim

Requests a facial animation from the specified dictionary.

```lua
PlayFacialAnim(ped: Ped, animationHash: Hash, dictionaryHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `animationHash` (Hash): Identifier of the facial animation.
- `dictionaryHash` (Hash): Identifier of its animation dictionary.

## Returns

No return value.

## Notes

Client only.

See also: SetPedCanUseAutoConversationLookat, ClearFacialIdleAnimOverride
