# mdthis

Simpel cli to generate mdfiles

### Formats

- pdf

### Usage

Let's say we have a pdf that has no text selection:
```
file.pdf
```

now do:

```
nix run github:sempruijs/mdthis -- file.pdf
```

This runs ocr on the pdf and outputs it as ```file.md```.

Enjoy

MIT
