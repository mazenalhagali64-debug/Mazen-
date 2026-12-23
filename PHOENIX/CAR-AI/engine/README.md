# Offline intent engine

This package has no third-party runtime dependencies.

## Run

```sh
node --test
node src/cli.mjs "افتح بلور الشوفير"
node src/cli.mjs "سكّت الموسيقى"
```

All outputs are JSON proposals. This engine is not connected to a vehicle and cannot execute controls.

## Extend safely

- Add phrase variants to the router only when they have an unambiguous meaning.
- Add a test for every new phrase.
- Keep ambiguous requests as clarification results.
- Keep the capability catalogue at `../catalog/intents.json` synchronized with the implementation.
- Do not add a real vehicle adapter in this prototype.
