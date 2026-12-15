# The link between the game and macca-net

The game never talks to the network. `macca-net` holds the connection to the server, and the two programs exchange
messages and files through memory shared on the same PC.

- One shared memory per game session, with a random name, for the current Windows user only.
- One bounded queue in each direction: a slow side never makes the other one grow without limit.
- Each side gives a sign of life, so that the other one knows when it has stopped.

Adding a frame: declare it in `crates/macca-link` and raise the version of the link. Both programs must agree on it.

The link is at version 3: the last world beat confirmed by the server is kept in eight bytes that were reserved in the
header, and reads zero with an older writer. No frame changed. On a normal exit, the game tries to write `END` before it
raises its leaving flag; nothing follows `END`.
