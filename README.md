<img src="assets/ant-on-transparent.png" align="center" width="250" alt="ant">

### 🐜 ant
... is a small Jai-inspired system programming language

⚠️ Ant is in prototype phase.

🚧 Work in progress - the core of the language is mostly functional,
but parts of the standard library are still unfinished.

### Example
```ant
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
ant main.ant ./std/io.ant
```

### Install
```
cargo install --git https://github.com/ant-language/ant.git
```
