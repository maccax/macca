---
name: pagemon
kind: command
where: F8
permission: command.pagemon
---

# pagemon

Opens a live panel in the game: what each web page takes, in milliseconds per second, the heaviest first, with the animations it runs, the elements it holds and the function that takes most of the time. The last line is the layout and the painting, for all of them together. pagemon 0 closes it, pagemon alone switches it. The Pages button at the top of the F8 console does the same. Closed, it measures nothing. On a server, it needs the right command.pagemon, unless console_playerTools is 1.

```text
pagemon [1 | 0]
```

## Example

```text
pagemon 1
```
