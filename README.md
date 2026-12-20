<img src="assets/astronaut.png" align="right" width="250" alt="Alan astronaut">

### 💫 Alan
... is a small Jai-inspired system programming language

⚠️ Alan is in prototype phase.

🚧 Work in progress - the core of the language is mostly functional,
but parts of the standard library are still unfinished.

### Example
```alan
main :: || {
  greetings := .[
    "Hello, Sailor!",
    "Hola, Marinero!",
    "Привет, Моряк!",
    "Прывітанне, марак!",
    "Привіт, моряку",
    "Hallo, Seemann!",
    "やあ、船乗りさん"
  ];
  for i: u64 = 0; i < greetings.len; i += 1 {
    println(greetings[i]);
  }
}
```

```shell
alan main.ln ./std/io.ln
```

### Install
```
cargo install --git https://github.com/alan-language/alan.git
```
