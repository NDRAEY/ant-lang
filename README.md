## 🐜 Ant
... is a small Jai-inspired system programming language

## Example
```jai
#use "io.ant";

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
  for i := 0; i < greetings.len; i += 1 {
    println("Hello, world!");
  }
}
```
