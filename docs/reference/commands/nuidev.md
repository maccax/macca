---
name: nuidev
kind: command
where: F8
permission: none
---

# nuidev

Shows the page of a resource from the tool that builds it on this PC, Vite for example: a change saved in the editor appears in the game at once. The page keeps its callbacks and its messages. Without an address, the page comes from its own files again. Only on a server that runs on this PC.

```text
nuidev <resource> [address]
```

## Example

```text
nuidev garage http://localhost:5173/
```
