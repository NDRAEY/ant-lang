## 🐜 alan
... is a small system programming language: a simple alternative to C with Jai-flavored syntax and manual memory.

### Goals
- Simple and lightweight
- Clean and readable syntax
- Easy to learn and use

### Non-goals
- OOP bullshit
- Generics, traits, or inheritance
- Automatic memory management

## Lexical structure
Source files are UTF-8 text.

### Comments
A line comment starts with `//` and runs to the end of the line. A block comment starts with `/*`, ends with `*/`, and does not nest. Here are some examples:

```
// a line comment
/* a block comment
   over several lines */
```

### Identifiers
An identifier starts with a letter or `_` and may contain letters, digits, or `_`.

```
player_count := 3;
MAX_PLAYERS :: 8;
Player :: struct { id: s32; }
```

### Keywords
The following words are reserved:

```
if else while for break continue return defer struct enum extern as size_of true false nil
```

## Literals
A literal takes the type its context expects. With no context, literal type fallbacks to default one.

### Int
An int number may be decimal, hexadecimal (0x), or binary (0b), and may contain _ between digits.

```
42
1_000_000
0xFF
0b1010_0101
```

Int literal fallback type is `s32`

### Float
A float literal has a decimal point or scientific notation.

```
3.14
2.5e10
1e-3
```

Float literal fallback type is `f32`

### Bool
`true` and `false` are bool literals.

### nil
`nil` is the null pointer and converts to any pointer type.

### String
A string literal is written in double quotes. Its type is `[]u8`, a slice of UTF-8 bytes.

```
a := "hello, world!"
b := "hello,\n Mike!"
c := "🏆 winner!"
```

Supported escape sequences:

```
\n \r \t \x{..}
\o{..} \u{....} \U{........}
\" \0
```

### Chars
A character literal is written in single quotes.

```
letter := 'a';
newline: s32 = '\n';
is_digit := c >= '0' && c <= '9';
```

Char literal fallback type is `u8`

### Operators and punctuation

```
+  -  *  /  %  &  |  ^  <<  >>
==  !=  <  <=  >  >=  &&  ||  !
=  +=  -=  *=  /=  %=  &=  |=  ^=
.  .*  ,  ;  :  ::  :=  ->  ( )  [ ]  { }  .{ .[ .(  #
```

## Types
Every value has a type that is known at compile time.

### Numerics
Here is the table of all the supported numeric types:

| Type  | Size    | Range or format        |
| ----- | ------- | ---------------------- |
| s8    | 1 byte  | -128 to 127            |
| s16   | 2 bytes | -32,768 to 32,767      |
| s32   | 4 bytes | about ±2.1 billion     |
| s64   | 8 bytes | about ±9.2 * 10^18     |
| u8    | 1 byte  | 0 to 255               |
| u16   | 2 bytes | 0 to 65,535            |
| u32   | 4 bytes | 0 to about 4.3 billion |
| u64   | 8 bytes | 0 to about 1.8 × 10^19 |
| f32   | 4 bytes | IEEE 754 single        |
| f64   | 8 bytes | IEEE 754 double        |

Here are some examples:
```
level : u8  = 255;
ratio : f32 = 0.25;
big   : s64 = 9_000_000_000;
```

### Bool
`bool` holds `true` or `false`. It takes one byte.

```
alive : bool = true;
if alive { /* ... */ }
if count != 0 { /* ... */ }
```

### Casts
`x as T` converts `x` to type `T` if possible and panics in compile time if not

```
f : f32 = 3.9;
i := f as s32;
b := 300 as u8;
n : s32 = 5;
x := n as f64 * 0.5;
wide := n as s64 as f64;
```

### Pointers
`*T` is the address of a `T`. Its size is the machine word.
`nil` represents type-erased nil pointer.

```
a   : s32 = 478;
b   : *s32 = &a;
c   : **s32 = &b;
d   : s32 = b.*;
e   : s32 = c.*.*; 
buf : *u8 = nil;
```

### Arrays
`[N]T` is `N` values of type `T` stored one after another. `N` is an integer literal written in the type itself; a constalan name cannot stand in for it.

```
row : [8]u8; // 8 bytes, zero-initialized
grid : [3][3]s32; // array of 3 arrays of 3 s32

a : [2]u8 = .[1, 2];
b : [3]u8 = .[3, 4, 5];
names : [2][]u8 = .[a as []u8, b as []u8];  // array of 2 slices
```

### Slices
`[]T` is a view of consecutive values: a pointer plus a count. It does not own the memory it points to. An array converts to a slice explicitly.

```
nums : [4]s32 =  .[1, 2, 3, 4];
view : []s32  =  nums as []s32;
print_count  :=  view.len;
```

### Tuples
A tuple is an ordered list of values with possibly different types, always written in parentheses.
Tuple field can be accessed through field number with index notation.

```
minmax :: |a: s32, b: s32| -> (s32, s32) {
  if a < b { return .(a, b); }
  return .(b, a);
}

r := minmax(9, 4);
low := r[0];
high := r[1];
```


### Never
Never type means that value of this type will *never* be created.

```
exit :: |code: s32| -> ! {
  ...
}

a := exit(123); // `a` will never be created
```

### Procedures
The type of a procedure is written like its signature without names. A value of this type is a pointer to code.

```
Binary :: |s32, s32| -> s32;
add :: |a: s32, b: s32| -> s32 { return a + b; }
op : Binary = add;
result := op(2, 3);             // 5
```

### Named types
`struct` and `enum` declarations create new named types. Two named types are the same only if they come from the same declaration, even if their fields match. See [Structs](#structs) and [Enums](#enums).

## Declarations
A declaration binds a name to something. The separator tells you what kind: `::` binds a constalan, a procedure, or a type that never changes; `:=` and `: T =` binds a variable. Top-level declarations may appear in any order and may refer to each other.

### Constalans
A constalan is written `NAME :: value;`. Constalan value must be a constalan expression. Constalans don't support shadowing.

```
MAX_ENEMIES :: 64;
GRAVITY     :: 9.81;
TITLE       :: "alan demo";
DEBUG       :: false;
A           :: B + 1;        // ok: constalan expression
C           :: size_of(s32); // ok: constalan expression
D           :: main();       // error: not a constalan expression
```

### Variables
`name : T = value;` declares a variable with an explicit type. `name := value;` infers the type from the value. `name : T;` declares a variable and fills it with zero bytes. A variable lives until the end of the block that declares it.

```
count : s32; // 0
score := 10;
ratio := 0.5;
flag  : bool = false;
buf   : [4]u8 = .[0, 0, 0, 0];
```

Variable shadowing is supported.

```
a : s32  = 0;
a : bool = true;
```

## Expressions and operators

### Precedence
Operators are listed from the tightest binding to the loosest. Operators in the same row group left to right.

| Level | Operators         | Meaning                              |
| ----- | ----------------- | ------------------------------------ |
| 1     | a.b a[i] f(x) x.* | member, index, call, dereference     |
| 2     | -x !x &x          | negate, not, address-of              |
| 3     | x as T            | cast                                 |
| 4     | * / %             | multiply, divide, remainder          |
| 5     | + -               | add, subtract                        |
| 6     | << >>             | shifts                               |
| 7     | &                 | bit-and                              |
| 8     | ^                 | bit-xor                              |
| 9     | \|                | bit-or                               |
| 10    | == != < <= > >=   | comparison                           |
| 11    | &&                | logical and                          |
| 12    | \|\|              | logical or                           |

Assignment is a statement, not an expression, so `a = b = c` is an error.

### Arithmetic and comparison
Both operands of a binary operator must have the same type. / on integers truncates toward zero. >> on signed integers is an arithmetic shift and on unsigned integers a logical one.

```
a := 7;
b := 2;
sum  := a + b;        // 9
quot := a / b;        // 3
rem  := a % b;        // 1
mask := a & 3;        // 3
big  := a > b;        // true
mix  := a + 1.5;      // error: s32 + f32, convert with as
```

### Logical operators
`&&` and `||` work on bool values and stop evaluating as soon as the result is known.

```
if p != nil && p.health > 0 {
  // p.health is read only when `p` is not `nil`
}
```

### Assignment
`=` stores a value. The compound forms `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, and `^=` apply the operator and store the result. The left side is evaluated once.

```
x := 1;
x = 10;
x += 5;       // 15
x *= 2;       // 30
grid[i] *= 2; // grid[i] is evaluated once
```

There are no `++` or `--` operators. To add or subtract one, write `x += 1` or `x -= 1`.

### size_of

```
size_of(T) is the size of a type in bytes, as a `u64`. It accepts a type, not a value.
size_of(s32)       // 4
size_of([10]u8)    // 10
size_of(Point)     // sum of the fields plus padding
```

## Procedures
A procedure is a constalan whose value is a procedure literal: a parameter list between vertical bars, an optional result type after `->`, and a body. Procedures can be declared in any order at the top level and can call each other freely.

### Parameter lists
Parameters are written between vertical bars, never parentheses. Parentheses are kept for grouping, calls, and tuples, so a procedure literal can never be mistaken for a tuple type or a parenthesized expression. A procedure with no parameters has an empty list, written ||. Where an expression is expected, the compiler reads || as an empty list; everywhere else it is logical or. Calls still use parentheses.

```
add   :: |a: s32, b: s32| -> s32 { return a + b; }
greet :: || { }             // no parameters
Op    :: |s32, s32| -> s32; // a procedure type

r := add(1, 2);             // calls use parentheses
```

### Declaring and calling
```
add :: |a: s32, b: s32| -> s32 {
  return a + b;
}

greet :: || {
  // no result: no `->`
}

x := add(2, 3);   // 5
greet();
```

Parameters are passed by value. To let a procedure change the caller's data, pass a pointer.

```
increment :: |p: *s32| {
  p.* += 1;
}

n : s32 = 5;
increment(&n);    // n is 6
```

### Results and return
`return value;` leaves the procedure with a result. In a procedure with no result, `return;` leaves early. The compiler rejects a procedure with a result if some path reaches the closing brace without returning.

```
sign :: |x: s32| -> s32 {
  if x < 0 { return -1; }
  if x > 0 { return 1; }
  return 0;
}

log_line :: |level: s32| {
  if level < 2 { return; }
  // ...
}
```

### Multiple return values
A procedure can return multiple values through tuples.

```
open_file :: |path: []u8| -> (*File, bool) {
  ...
}

file, ok := open_file(...);
if ok {
  ...
}
```

### Recursion
A procedure may call itself or a procedure declared anywhere in the file.

```
fact :: |n: s64| -> s64 {
  if n <= 1 { return 1; }
  return n * fact(n - 1);
}

is_even :: |n: s32| -> bool {
  if n == 0 { return true; }
  return is_odd(n - 1);
}

is_odd :: |n: s32| -> bool {
  if n == 0 { return false; }
  return is_even(n - 1);
}
```

### Procedures as values
A procedure name used without a call is a value of a procedure type. It can be stored in a variable, passed as an argument, or kept in a struct field.

```
double :: |x: s32| -> s32 { return x * 2; }

apply :: |f: |x: s32| -> s32, x: s32| -> s32 {
  return f(x);
}

r := apply(double, 21);   // 42
```

## External procedures
A procedure whose implementation lives in a linked library is external.
`extern` keyword provides bindings for the external procedure.
`#link` directive links a library with program.

```
#link "libm";

sin :: extern "sin" |a: f64| -> f64;
```

## Structs
A struct groups named fields into one type. Fields are stored in declaration order with the padding a C compiler would insert.

### Declaring a struct
A field is `name: Type;`

```
Entity :: struct {
  id:     s32;
  name:   []u8;
  health: s32;
  alive:  bool;
}
```

### Struct literals
A literal is written `Type.{ ... }`. With positional values it lists every field in order; with names it may list fields in any order. Skipped named fields are zeroed. Positional and named fields could not be mixed.

```
Entity :: struct { id: u32; name: []u8; }
Point :: struct { x: s32; y: s32; }

p := Point.{3, 4};
e := Entity.{id = 7, name = "orc"};
```

### Field access
`value.field` reads or writes a field. When the left side is a pointer, the same syntax reaches through it.

```
e.health -= 10;

pe := &e;
pe.health = 50;        // writes e.health
pe.*.health = 60;      // the same, with an explicit dereference
```

### Nesting and self-reference
A struct may contain other structs by value. It may contain itself only through a pointer, because a value of itself would have no finite size. The compiler reports a cycle of by-value fields, including through arrays.

```
Rect :: struct {
  min: Point;
  max: Point;
}

Node :: struct {
  value: s32;
  next:  *Node; // fine
}

Bad :: struct {
  inner: Bad;   // error: Bad contains itself
}
```

Structs are copied on assignment and when passed to a procedure. Use a pointer to avoid the copy.

## Enums
An enum is a type with a fixed set of named values. Each member is an integer underneath. Each member could be accessed through global constalans of enum's type under it's own name.

### Declaring an enum
Members are separated by ;. The first member is 0 and each next one is the previous plus one. The underlying type is `s32` unless written after enum.

```
Color :: enum {
  RED;       // 0
  GREEN;     // 1
  BLUE;      // 2
}

TileKind :: enum u8 {
  EMPTY;
  WALL;
  DOOR;
}
```

### Explicit values
A member may be given a literal value with `NAME :: value;`. The next member continues from it.

```
HttpStatus :: enum u16 {
  OK         :: 200;
  CREATED;   // 201
  NOT_FOUND  :: 404;
}
```

### Converting to and from integers
Enums never convert implicitly. Use as in either direction. Converting an integer that matches no member produces a value with no name; the program is responsible for checking.

```
n := BLUE; // 2
c := 1 as Color;  // GREEN
```

## Pointers in practice
Pointers are the only way to refer to data without copying it, so they carry most of what references and generics do in other languages.

### Taking an address and reading it
`&` takes an address, `.*` reads value behind a pointer.

```
x := 10;
p := &x; // p: *s32
y := p.*; // 10
p.* = 20; // x is 20
```

### nil
`nil` converts to any pointer type. A pointer declared without a value is `nil`. Dereferencing `nil` is undefined behavior, so check before use.

```
find :: |items: []Entity, id: s32| -> *Entity {
  for i := 0; i < items.len; i += 1 {
    if items[i].id == id { return &items[i]; }
  }
  return nil;
}

e := find(world, 7);
if e != nil { e.health = 0; }
```

A pointer can be indexed like an array with `p[i]`, which reads the i-th element after the one `p` points to.

## Arrays and slices
### Arrays
An array has a fixed length that is part of its type. `.len` gives array length as `s32`.

```
scores : [5]s32; // [0, 0, 0, 0, 0]
scores[0] = 90;
scores[4] = 75;
n := scores.len; // 5

board : [3][3]u8 = .[
  .[1, 2, 3],
  .[4, 5, 6],
  .[7, 8, 9]
];
board[1][2] = 7;
```

### Array literals
A literal is written `.[a, b, c]`. The number of elements must match the declared length.

```
primes : [4]s32 = .[2, 3, 5, 7];
origin : [2]f32; // [0.0, 0.0]
```

### Slices
A slice `[]T` has two fields: `.data`, a `*T`, and `.len`, an `s32`. An array becomes a slice explicitly. The slice shares the array's memory; changing one changes the other.

```
sum :: |values: []s32| -> s32 {
  total : s32 = 0;
  for i := 0; i < values.len; i += 1 {
    total += values[i];
  }
  return total;
}

nums : [3]s32 = .[4, 5, 6];
result := sum(nums as []s32); // 15

view : []s32 = nums as []s32;
view[0] = 40;        // nums[0] is now 40
```

### Indexing
`a[i]` reads or writes element `i` of an array, slice, or pointer. The index must be an integer. On an array or slice, an index outside `0` to `len - 1` panics, and a literal index that is out of range is a compile error. A pointer carries no length, so `p[i]` is not checked.

## Control flow
All bodies are blocks wrapped in `{ }`; a single statement without braces is not allowed. Conditions are written without parentheses and must be bool.

### `if` and `else`
`if` runs its block when the condition is `true`. else runs when it is `false`, and else if chains conditions.

```
if health <= 0 {
  state = DEAD;
} else if health < 20 {
  state = HURT;
} else {
  state = OK;
}
```

### `while`
`while` repeats its block as long as the condition is `true`. The condition is checked before every pass, including the first.

```
n := 100;
steps := 0;
while n > 1 {
  if n % 2 == 0 { n /= 2; } else { n = n * 3 + 1; }
  steps += 1;
}
```

### for
`for` is the C-style loop: `for init; condition; step { ... }`. The three parts are separated by `;`, there are no parentheses around them, and each may be empty.

- `init` runs once, before the first check. It is a declaration or an assignment, and a name it declares exists only inside the loop.
- `condition` is checked before every pass.
- `step` runs after every pass, including a pass that ended with continue.

```
for i := 0; i < 10; i += 1 {
  // i = 0, 1, ..., 9
}

for i : u64 = 0; i < size; i += 1 {   // explicit type
  bytes[i] = 0;
}

for i := 10; i > 0; i -= 2 {          // counting down by 2
  // 10, 8, 6, 4, 2
}
```

Iterating over a slice uses an index:

```
for i := 0; i < items.len; i += 1 {
  print_entity(&items[i]);
}
```

### `break` and `continue`
`break` leaves the innermost loop. `continue` skips to the next pass of the innermost loop

```
for i := 0; i < 100; i += 1 {
  if i % 2 == 1 { continue; }   // skip odd numbers
  if i > 20 { break; }          // stop after 20
  use_even(i);
}
```

### `return`
`return` leaves the current procedure at once, running any pending defer statements.

## `defer`
`defer` statement postpones a statement until the enclosing procedure ends. Several defer statements in one procedure run in reverse order, last registered first (LIFO)

### Releasing a resource
```
#use "std/alloc.alan"
#use "std/fs.alan"

process :: |path: []u8| -> bool {
  f := open_file(path);
  defer close_file(f);

  buf := alloc(4096);
  defer free(buf);

  if !read_all(f, buf, 4096) {
    return false;
  }
  return true;
}
```

### Order
Here is an illustrative example:

```
defer print("one");
defer print("two");
defer print("three");
print("body");
```

It prints: `body, three, two, one`

### Block
A set of statements can also be deferred. Here is an example:

```
defer {
  close(&file);
  print("defer works!");
}
```

## Error handling
`alan` has no exceptions and no special error type. A procedure that can fail returns a tuple whose last value says whether it worked. The caller must name every value, so a failure cannot be ignored by accident.

### A success flag
The simplest form returns a `bool`: `true` for success.

```
parse_digit :: |c: u8| -> (s32, bool) {
  if c < '0' || c > '9' { return .(0, false); }
  return .(c as s32 - '0' as s32, true);
}

v, ok := parse_digit(text[0]);
if !ok {
  // handle the failure
}
```

The value returned alongside false is unspecified; by convention it is the zero value.

### An error enum
When the caller needs to know why something failed, return an enum. Give it a member for success so the check reads naturally.

```
Error :: enum {
  NONE;
  NOT_FOUND;
  DENIED;
  OUT_OF_MEMORY;
}

open_file :: |path: []u8| -> (*File, Error) {
  if !exists(path)  { return .(nil, NOT_FOUND); }
  if !allowed(path) { return .(nil, DENIED); }
  return .(do_open(path), NONE);
}

f, err := open_file("data.bin");
if err != NONE {
  // act on err
}
```

## Panics
A `panic` is an unrecoverable failure caught by a check the compiler inserts. It prints a message with the file and line to standard error and ends the program at once with a nonzero exit code. Deferred statements do not run. Panics are for bugs in the program; expected failures use tuples, as above.

Here are some examples of panics:

```
a : u8 = 255;
a += 1;                 // panic: u8 overflow

n : s32 = 2147483647;
m := n + 1;             // panic: s32 overflow

z := 0;
q := 10 / z;            // panic: division by zero

b := 300 as u8;         // 44, no panic
```

```
arr : [4]s32 = .[0, 0, 0, 0];
i := 4;
arr[i] = 1;             // panic: index 4, length 4

s : []s32 = arr as []s32;
v := s[s.len];          // panic: out of bounds

arr[4] = 1;             // compile error: literal index out of range
```

### What is not checked
Dereferencing `nil`, using a freed pointer, and indexing through a raw pointer `p[i]` are not checked and are undefined behavior.

## Memory
`alan` never allocates behind your back. Memory comes from the stack or from explicit calls, and whoever allocated it is responsible for releasing it.

### Stack memory
Local variables, arrays, and structs live on the stack and disappear at the end of their block. Taking a pointer to one is fine as long as the pointer does not outlive the block.

```
make_point :: || -> *Point {
  p := Point.{1, 2};
  return &p; // bug: p is gone when the procedure returns
}
```

### Heap memory
The standard library provides `alloc :: |size: u64| -> *u8` and `free :: |p: *u8|`. Memory from `alloc` is not initialized. `free(nil)` does nothing.

```
e := alloc(size_of(Entity)) as *Entity;
defer free(e);

e.* = Entity.{id = 1, name = "hero"};
e.health += 10;
```

### Heap arrays
To allocate several values, multiply the size of one by the number of values, then index the resulting pointer.

```
count : s32 = 64;
bytes := size_of(Entity) * count as u64;

list := alloc(bytes) as *Entity;
defer free(list);

for i := 0; i < count; i += 1 {
  list[i] = Entity.{id = i};
}
```

## Files and imports
All files of a program share one namespace. The `#use` directive pulls another file in, and from then on everything declared at the top level of that file is visible everywhere, as if the program had been written in one file. alan has no module names, no prefixes, and no imports of single names.

### Importing a file
`#use "path";` includes the file at path, resolved relative to the file that contains the directive. It ends with `;` and can appear only at the top level of a file. It is not a textual paste: each file is parsed on its own, so errors point to the right file and line.

Here are some examples:
```
#use "vec.alan";
#use "lib/io.alan";
```

### Using what a file declares
Everything is used by its plain name.

```
// vec.alan
Vec2 :: struct { x: f32; y: f32; }

length :: |v: Vec2| -> f32 {
  // ...
}
```

```
// main.alan
#use "vec.alan";

main :: || {
  v := Vec2.{x = 3, y = 4};
  l := length(v);
}
```

### One scope
Constalans don't support shadowing as mentioned.

```
// a.alan
count :: || -> s32 { return 1; }
```

```
// b.alan
count :: || -> s32 { return 2; }   // error: redeclaration
```

### Importing each file once
A file that is imported from several places is loaded once. Files may import each other, because all top-level declarations are collected before any name is resolved.

```
// a.alan
#use "b.alan";

// b.alan
#use "a.alan";      // fine
```

## Program structure
### Entry point

A program starts at `main` procedure in the root file. `main` has no parameters. It either has no result, in which case the exit code is 0, or returns an s32 exit code.

```
#use "io.alan";

main :: || -> s32 {
  print("hello, alan\n");
  return 0;
}
```

### Declaration order
Top-level declarations can be written in any order, in any file.
