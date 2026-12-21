## Overview
 
🧑‍🚀 Alan is a small systems programming language: a simple alternative to C with Jai-flavored syntax and manual memory management. It has no compile-time code execution yet.
 
### Goals
 
- Simple and lightweight
- Clean and readable syntax
- Easy to learn and use
 
### Non-goals
 
- Object-oriented programming
- Generics, traits, or inheritance
- Automatic memory management
 
### Key decisions
 
- **Everything at the top level is a constant.** Types, procedures, external procedures, and values are bound with `::`.
- **Constants hold literals only.** A constant cannot refer to another constant or call a procedure, so the compiler needs no constant evaluator.
- **No global variables.** Shared state is passed explicitly through pointer parameters.
- **Types never depend on values.** An array length is an integer literal written in the type.
- **Order does not matter.** Top-level declarations may appear in any order, in any file.
- **C interop is direct.** External procedures are bound by symbol name with `extern` and use the C ABI.
 
## Lexical structure
 
Source files are UTF-8 text. Spaces, tabs, and newlines separate tokens and have no other meaning.
 
### Comments
 
A line comment starts with `//` and runs to the end of the line. A block comment starts with `/*`, ends with `*/`, and does not nest.
 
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
 
```
if else case while for break continue return defer
struct enum extern as size_of true false nil
```
 
Names of built-in types (`s32`, `u8`, `f32`, `bool`, ...) are predeclared identifiers, not keywords.
 
### Literals
 
A literal takes the type its context expects. With no context, it takes its default type.
 
| Literal | Form | Examples | Default type |
| --- | --- | --- | --- |
| Integer | decimal, hex `0x`, binary `0b`; `_` allowed between digits | `42`, `1_000_000`, `0xFF`, `0b1010_0101` | `s32` |
| Float | decimal point or exponent | `3.14`, `2.5e10`, `1e-3` | `f32` |
| Bool | `true`, `false` | `true` | `bool` |
| Nil | `nil` | `nil` | converts to any pointer type |
| Character | one character in single quotes | `'a'`, `'\n'` | `u8` |
| String | UTF-8 text in double quotes, stored with a trailing zero byte | `"hello, world!"` | `*u8` |
 
Escape sequences in character and string literals:
 
```
\n  \r  \t  \"  \'  \\  \0
\x{..}  \o{..}  \u{....}  \U{........}
```
 
### Operators and punctuation
 
```
+  -  *  /  %  &  |  ^  <<  >>
==  !=  <  <=  >  >=  &&  ||  !
=  +=  -=  *=  /=  %=  &=  |=  ^=
.  .*  ,  ;  :  ::  :=  ->  ( )  [ ]  { }  .{  .[  .(
```
 
`|` and `||` have two meanings. Directly after `::` (or `: T :`), `|` opens a parameter list and `||` is an empty parameter list; in a type position the same tokens start a procedure type. Inside an expression, `|` is bitwise or and `||` is logical or. The lexer always emits `||` as one token; the parser decides by position.
 
## Types
 
Every value has a type known at compile time. There are no implicit conversions between types, except that a literal takes the type its context expects and `nil` converts to any pointer type.
 
### Numerics
 
| Type | Size | Range or format |
| --- | --- | --- |
| `s8` | 1 byte | -128 to 127 |
| `s16` | 2 bytes | -32,768 to 32,767 |
| `s32` | 4 bytes | about ±2.1 × 10^9 |
| `s64` | 8 bytes | about ±9.2 × 10^18 |
| `u8` | 1 byte | 0 to 255 |
| `u16` | 2 bytes | 0 to 65,535 |
| `u32` | 4 bytes | 0 to about 4.3 × 10^9 |
| `u64` | 8 bytes | 0 to about 1.8 × 10^19 |
| `f32` | 4 bytes | IEEE 754 single |
| `f64` | 8 bytes | IEEE 754 double |
 
```
level : u8  = 255;
ratio : f32 = 0.25;
big   : s64 = 9_000_000_000;
```
 
### Bool
 
`bool` holds `true` or `false` and takes one byte. Conditions must be `bool`; a number is not accepted.
 
```
alive : bool = true;
if alive { /* ... */ }
if count != 0 { /* ... */ }
```
 
### Pointers
 
`*T` is the address of a `T`. Its size is the machine word. `nil` is the null pointer.
 
```
a   : s32  = 478;
b   : *s32 = &a;
c   : **s32 = &b;
d   : s32  = b.*;
e   : s32  = c.*.*;
buf : *u8  = nil;
```
 
### Arrays
 
`[N]T` is `N` values of type `T` stored one after another. `N` is an integer literal written in the type itself; a constant name cannot stand in for it, so types never depend on values.
 
```
row  : [8]u8;       // 8 bytes, zero-initialized
grid : [3][3]s32;   // array of 3 arrays of 3 s32
```
 
### Slices
 
`[]T` is a view of consecutive values: a `.data` pointer of type `*T` and a `.len` of type `s32`. It does not own the memory it points to. An array becomes a slice explicitly with `as`.
 
```
nums : [4]s32 = .[1, 2, 3, 4];
view : []s32  = nums as []s32;
count := view.len;              // 4
```
 
### Tuples
 
`(A, B, ...)` is an ordered list of values with possibly different types. A tuple literal is written `.(a, b)`. Elements are read by index with a literal: `r[0]`, `r[1]`.
 
```
minmax :: |a: s32, b: s32| -> (s32, s32) {
  if a < b { return .(a, b); }
  return .(b, a);
}
 
r    := minmax(9, 4);
low  := r[0];
high := r[1];
```
 
### Never
 
`!` is the type of an expression that never produces a value. A procedure with result `!` never returns.
 
```
exit :: |code: s32| -> ! { /* ... */ }
```
 
### Procedure types
 
A procedure type is a signature without parameter names. A value of this type is a pointer to code.
 
```
add :: |a: s32, b: s32| -> s32 {
   return a + b;
}
 
op : |s32, s32| -> s32 = add;
result := op(2, 3);   // 5
```
 
### Named types
 
`struct` and `enum` declarations create new named types. Two named types are the same only if they come from the same declaration, even if their fields match.
 
### Casts
 
`x as T` converts `x` to type `T`. A cast between types that cannot convert is a compile error.
 
| From | To | Result |
| --- | --- | --- |
| integer | narrower integer | keeps the low bits: `300 as u8` is `44` |
| integer | wider integer | sign-extends a signed source, zero-extends an unsigned one |
| float | integer | truncates toward zero: `3.9 as s32` is `3` |
| integer | float | nearest representable value |
| enum | integer, or the reverse | the underlying value; an integer that matches no member gives a nameless value |
| `[N]T` | `[]T` | a slice over the array |
| `*A` | `*B` | the same address, reinterpreted |
 
```
i    := f as s32;
x    := n as f64 * 0.5;
wide := n as s64 as f64;
```
 
## Declarations
 
A declaration binds a name. The separator tells what kind: `::` binds a constant (a value, a procedure, or a type) and `:=` binds a variable. Writing a type between the colons gives the explicit form of each.
 
| Form | Meaning |
| --- | --- |
| `name :: value;` | constant, type taken from the value |
| `name : T : value;` | constant with an explicit type |
| `name := value;` | variable, type taken from the value |
| `name : T = value;` | variable with an explicit type |
| `name : T;` | variable filled with zero bytes |
 
### Constants
 
The value of a constant must be a literal: a number, character, string, `true`, `false`, `nil`, or a struct or array literal whose elements are themselves literals.
 
```
MAX_ENEMIES :: 64;
GRAVITY     :: 9.81;
TITLE       :: "Alan demo";
DEBUG       :: false;
RADIUS : f32 : 5;                 // literal takes the explicit type
WHITE       :: Color.{255, 255, 255, 255};
 
A :: B + 1;                       // error: refers to another constant
C :: size_of(s32);                // error: not a literal
D :: main();                      // error: not a literal
```
 
Constants cannot be shadowed: a name bound with `::` is unique across the whole program.
 
Types and procedures are constants too. They may refer to each other and to any top-level name, in any order.
 
### Variables
 
A variable lives until the end of the block that declares it. Variables can be declared only inside a procedure body.
 
```
count : s32;               // 0
score := 10;               // s32
ratio := 0.5;              // f32
flag  : bool = false;
buf   : [4]u8 = .[0, 0, 0, 0];
p     : *Entity;           // nil
```
 
A variable may shadow an earlier variable, also in the same block:
 
```
a : s32  = 0;
a : bool = true;
```
 
### No global variables
 
`:=` and `: T =` at the top level are errors. Shared state is passed explicitly, usually as a pointer parameter (see `g: *Game` in the example).
 
## Expressions and operators
 
### Precedence
 
Operators are listed from the tightest binding to the loosest. All binary operators group left to right.
 
| Level | Operators | Meaning |
| --- | --- | --- |
| 1 | `a.b`  `a[i]`  `f(x)`  `x.*`  `T.{...}` | member, index, call, dereference, struct literal |
| 2 | `-x`  `!x`  `&x` | negate, not, address-of |
| 3 | `x as T` | cast |
| 4 | `*`  `/`  `%` | multiply, divide, remainder |
| 5 | `+`  `-` | add, subtract |
| 6 | `<<`  `>>` | shifts |
| 7 | `&` | bitwise and |
| 8 | `^` | bitwise xor |
| 9 | `\|` | bitwise or |
| 10 | `==`  `!=`  `<`  `<=`  `>`  `>=` | comparison |
| 11 | `&&` | logical and |
| 12 | `\|\|` | logical or |
 
Bitwise operators bind tighter than comparisons, so `flags & MASK == 0` means `(flags & MASK) == 0`. Comparisons do not chain: `a < b < c` is an error.
 
### Arithmetic and comparison
 
Both operands of a binary operator must have the same type. `/` on integers truncates toward zero. `>>` is an arithmetic shift on signed integers and a logical shift on unsigned ones.
 
```
a := 7;
b := 2;
sum  := a + b;      // 9
quot := a / b;      // 3
rem  := a % b;      // 1
mask := a & 3;      // 3
big  := a > b;      // true
mix  := a + 1.5;    // error: s32 + f32, convert with as
```
 
### Logical operators
 
`&&`, `||`, and `!` work on `bool` only. `&&` and `||` stop evaluating as soon as the result is known.
 
```
if p != nil && p.health > 0 {
  // p.health is read only when p is not nil
}
```
 
### Assignment
 
Assignment is a statement, not an expression, so `a = b = c` is an error. The left side must be a variable, a field, an element, or `p.*`. Compound forms `+=  -=  *=  /=  %=  &=  |=  ^=` apply the operator and store the result; the left side is evaluated once.
 
```
x := 1;
x = 10;
x += 5;         // 15
x *= 2;         // 30
grid[i] *= 2;   // grid[i] is evaluated once
```
 
There are no `++` or `--` operators; write `x += 1` or `x -= 1`.
 
### size\_of
 
`size_of(T)` is the size of a type in bytes, as a `u64`. It takes a type, not a value.
 
```
size_of(s32)      // 4
size_of([10]u8)   // 10
size_of(Point)    // sum of the fields plus padding
```
 
## Procedures
 
A procedure is a constant whose value is a procedure literal: a parameter list between vertical bars, an optional result type after `->`, and a body.
 
```
add :: |a: s32, b: s32| -> s32 {
  return a + b;
}
 
greet :: || {
  // no parameters, no result
}
 
x := add(2, 3);   // 5
greet();
```
 
Parameters are written between vertical bars, never parentheses, so a procedure literal is never mistaken for a tuple or a parenthesized expression. Calls use parentheses. Every parameter has a type.
 
### Passing arguments
 
Arguments are passed by value; structs and arrays are copied. To let a procedure change the caller's data, pass a pointer.
 
```
increment :: |p: *s32| {
  p.* += 1;
}
 
n : s32 = 5;
increment(&n);    // n is 6
```
 
### Results and return
 
`return value;` leaves the procedure with a result. In a procedure without `->`, `return;` leaves early. A procedure with a result is rejected if some path reaches the closing brace without returning.
 
```
sign :: |x: s32| -> s32 {
  if x < 0 { return -1; }
  if x > 0 { return 1; }
  return 0;
}
```
 
A procedure returns several values through a tuple:
 
```
open_file :: |path: *u8| -> (*File, bool) { /* ... */ }
 
r := open_file("data.bin");   // r[0]: *File, r[1]: bool
```
 
### Recursion
 
A procedure may call itself or any procedure declared anywhere in the program.
 
```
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
 
apply :: |f: |s32| -> s32, x: s32| -> s32 {
  return f(x);
}
 
r := apply(double, 21);   // 42
```
 
### External procedures
 
`extern` binds a procedure implemented in a linked library. The string is the symbol name for the linker; the name on the left is the name in Alan. There is no body, and the declaration ends with `;`. External procedures use the C ABI of the target; structs passed by value follow the C rules.
 
```
sin           :: extern "sin" |a: f64| -> f64;
is_key_down   :: extern "IsKeyDown" |key: s32| -> bool;
begin_drawing :: extern "BeginDrawing" ||;
```
 
## Structs
 
A struct groups named fields into one type. Fields are stored in declaration order with the padding a C compiler would insert, so an Alan struct matches the C struct with the same fields.
 
### Declaring a struct
 
A field is `name: Type`. Fields are separated by `;`; the `;` after the last field is optional.
 
```
Entity :: struct {
  id:     s32;
  name:   *u8;
  health: s32;
  alive:  bool;
}
 
Color :: struct { r: u8; g: u8; b: u8; a: u8 }
```
 
### Struct literals
 
A literal is written `Type.{ ... }`.
 
| Form | Example | Rule |
| --- | --- | --- |
| Positional | `Point.{3, 4}` | lists every field, in order |
| Named | `Entity.{id = 7, name = "orc"}` | any order; skipped fields are zeroed |
 
The two forms cannot be mixed in one literal. Values are separated by commas; a trailing comma is allowed. A field value can be any expression, including a call or another literal:
 
```
g := Game.{
  left  = Paddle.{x = 20,  y = 185},
  right = Paddle.{x = 770, y = 185},
  ball  = new_ball()
};
```
 
The `.{` token cannot be confused with a block `{`, so a struct literal may appear in an `if` or `while` condition without parentheses.
 
### Field access
 
`value.field` reads or writes a field. When the left side is a pointer, use `.*` to dereference it.
 
```
e.health -= 10;
 
pe := &e;
pe.*.health = 60;    // the same, with an explicit dereference
```

### Nesting and self-reference
 
A struct may contain other structs by value. It may contain itself only through a pointer, because a value of itself would have no finite size. The compiler reports any cycle of by-value fields, including through arrays.
 
```
Rect :: struct { min: Point; max: Point; }
 
Node :: struct {
  value: s32;
  next:  *Node;    // fine
}
 
Bad :: struct {
  inner: Bad;      // error: Bad contains itself
}
```
 
Structs are copied on assignment and when passed to a procedure. Use a pointer to avoid the copy.
 
## Enums
 
An enum is a named type with a fixed set of named integer values. Each member is also a top-level constant of the enum's type, reachable by its own name.
 
### Declaring an enum
 
Members are separated by `;`. The first member is 0 and each next one is the previous plus one. The underlying type is `s32` unless an integer type follows `enum`.
 
```
Direction :: enum {
  NORTH;     // 0
  EAST;      // 1
  SOUTH;     // 2
  WEST;      // 3
}
 
TileKind :: enum u8 {
  EMPTY;
  WALL;
  DOOR;
}
```
 
### Explicit values
 
A member may be given a value with `NAME :: value;`. As with any constant, the value must be an integer literal. The next member continues from it.
 
```
HttpStatus :: enum u16 {
  OK        :: 200;
  CREATED;              // 201
  NOT_FOUND :: 404;
}
```
 
### Converting to and from integers
 
Enums never convert implicitly; use `as` in either direction. An integer that matches no member converts to a value with no name; the program is responsible for checking.
 
```
d := SOUTH;               // Direction
n := SOUTH as s32;        // 2
k := 1 as Direction;      // EAST
```
 
## Pointers, arrays and slices
 
### Pointers
 
Pointers are the only way to refer to data without copying it. `&` takes an address and `.*` reads or writes the value behind a pointer.
 
```
x := 10;
p := &x;      // *s32
y := p.*;     // 10
p.* = 20;     // x is 20
```
 
`&` applies to the whole postfix chain to its right: `&g.*.left` means `&(g.*.left)`. Its operand must be addressable: a variable, a parameter, a field or element of an addressable value, or `p.*`. `&new_ball()` and `&5` are errors.
 
A pointer declared without a value is `nil`. Dereferencing `nil` is undefined behavior, so check before use.
 
```
find :: |items: []Entity, id: s32| -> *Entity {
  for i := 0; i < items.len; i += 1 {
    if items[i].id == id { return &items[i]; }
  }
  return nil;
}
 
e := find(world as []Entity, 7);
if e != nil { e.health = 0; }
```
 
A pointer can be indexed: `p[i]` is the `i`-th element after the one `p` points to. There is no other pointer arithmetic.
 
### Arrays
 
An array has a fixed length that is part of its type. `.len` gives the length as `s32`. An array literal is written `.[a, b, c]` and must have exactly as many elements as the declared length.
 
```
scores : [5]s32;                // [0, 0, 0, 0, 0]
scores[0] = 90;
n := scores.len;                // 5
 
primes : [4]s32 = .[2, 3, 5, 7];
board : [3][3]u8 = .[
  .[1, 2, 3],
  .[4, 5, 6],
  .[7, 8, 9]
];
board[1][2] = 7;
```
 
### Slices
 
An array is a value: assigning it or passing it to a procedure copies every element. To share an array instead, pass a slice. The slice shares the array's memory: changing one changes the other.
 
```
sum :: |values: []s32| -> s32 {
  total : s32 = 0;
  for i := 0; i < values.len; i += 1 {
    total += values[i];
  }
  return total;
}
 
nums : [3]s32 = .[4, 5, 6];
result := sum(nums as []s32);   // 15
 
view : []s32 = nums as []s32;
view[0] = 40;                   // nums[0] is now 40
```
 
### Indexing
 
`a[i]` reads or writes element `i` of an array, slice, or pointer. The index must be an integer.
 
## Control flow
 
Every body is a block in `{ }`; a single statement without braces is not allowed. Conditions are written without parentheses and must be `bool`. Each block opens a new scope.
 
### if and else
 
`if` runs its block when the condition is `true`. `else` runs when it is `false`, and `else if` chains conditions.
 
```
if health <= 0 {
  state = DEAD;
} else if health < 20 {
  state = HURT;
} else {
  state = OK;
}
```
 
### case

`case` compares one value with a list of arms and runs the block of the first arm that matches. It is Alan's counterpart of `switch` in C.

```
case 1 + 1 {
  1 -> {
    // not taken
  },
  2 -> {
    // taken
  }
} else {
  // any other value
}
```

- The value after `case` can be any expression and is evaluated once. Its type must be a signed or unsigned integer (`s8` to `s64`, `u8` to `u64`), a float (`f32`, `f64`), or an enum. A character is a `u8`. Other types, such as `bool`, pointers, and structs, are a compile error.
- An arm matches when the value is equal to it, as with `==`. For floats this is exact equality: `0.1 + 0.2` does not match `0.3`, and `NaN` matches no arm.
- Each arm is `value -> { ... }`. The value is any expression with number or enum type.
- Arms are separated by `,`; a comma after the last arm is allowed. Every body is a block.
- An optional `else { ... }` after the closing brace runs when no arm matches, as with `if`. Without it, a value that matches no arm does nothing.
- There is no fallthrough: after an arm's block, execution continues after the whole `case`.
- `case` is a statement, not an expression. `break` and `continue` inside an arm refer to the enclosing loop, not to the `case`.

```
case dir {
  NORTH -> { y -= 1; },
  SOUTH -> { y += 1; }
} else {
  // EAST or WEST
}
```

### while
 
`while` repeats its block while the condition is `true`. The condition is checked before every pass, including the first.
 
```
n := 100;
steps := 0;
while n > 1 {
  if n % 2 == 0 { n /= 2; } else { n = n * 3 + 1; }
  steps += 1;
}
```
 
### for
 
`for` is the C-style loop: `for init; condition; step { ... }`. The three parts are separated by `;`, have no parentheses around them, and each may be empty.
 
1. `init` runs once, before the first check. It is a declaration or an assignment; a name it declares exists only inside the loop.
2. `condition` is checked before every pass. An empty condition means `true`.
3. `step` runs after every pass, including a pass that ended with `continue`. It is an assignment or a call.
 
```
for i := 0; i < 10; i += 1 {
  // i = 0, 1, ..., 9
}
 
for i : u64 = 0; i < size; i += 1 {   // explicit type
  bytes[i] = 0;
}
 
for i := 10; i > 0; i -= 2 {          // 10, 8, 6, 4, 2
}
 
for ;; {                               // runs until break or return
}
```
 
### break and continue
 
`break` leaves the innermost loop. `continue` skips to the next pass of the innermost loop.
 
```
for i := 0; i < 100; i += 1 {
  if i % 2 == 1 { continue; }   // skip odd numbers
  if i > 20 { break; }          // stop after 20
  use_even(i);
}
```
 
### return
 
`return` leaves the current procedure at once. The returned value is evaluated first, then the pending `defer` statements of every block being left run, innermost block first.
 
## defer
 
`defer` postpones a statement or a block until the enclosing block ends: by reaching its closing brace, or by leaving it with `return`, `break`, or `continue`. Several deferred statements in one block run in reverse order, last registered first. A deferred statement cannot contain `return`, `break`, or `continue`.
 
Because `defer` is tied to the block, a `defer` inside a loop body runs at the end of every pass:
 
```
for i := 0; i < count; i += 1 {
  f := open_file(paths[i]);
  defer close_file(f);      // runs at the end of this pass
  process(f);
}
```
 
```
process :: |path: *u8| -> bool {
  f := open_file(path);
  defer close_file(f);
 
  buf := alloc(4096);
  defer free(buf);
 
  if !read_all(f, buf, 4096) {
    return false;     // free(buf), then close_file(f)
  }
  return true;
}
```
 
Order:
 
```
defer print("one");
defer print("two");
defer print("three");
print("body");
// prints: body, three, two, one
```
 
A block can be deferred as a whole:
 
```
defer {
  close(&file);
  print("defer works!");
}
```
 
## Error handling
 
Alan has no exceptions and no special error type. A procedure that can fail returns a tuple whose last value says whether it worked.
 
### A success flag
 
The simplest form returns a `bool`: `true` for success. The value returned with `false` is unspecified; by convention it is the zero value.
 
```
parse_digit :: |c: u8| -> (s32, bool) {
  if c < '0' || c > '9' { return .(0, false); }
  return .(c as s32 - '0' as s32, true);
}
 
r := parse_digit(text[0]);
if !r[1] {
  // handle the failure
}
```
 
### An error enum
 
When the caller needs to know why something failed, return an enum with a member for success.
 
```
Error :: enum {
  NONE;
  NOT_FOUND;
  DENIED;
  OUT_OF_MEMORY;
}
 
open_file :: |path: *u8| -> (*File, Error) {
  if !exists(path)  { return .(nil, NOT_FOUND); }
  if !allowed(path) { return .(nil, DENIED); }
  return .(do_open(path), NONE);
}
 
r := open_file("data.bin");
if r[1] != NONE {
  // act on r[1]
}
```
 
## Panics
 
A panic is an unrecoverable failure caught by a check the compiler inserts. It prints a message with the file and line to standard error and ends the program at once with a nonzero exit code. Deferred statements do not run. Panics are for bugs; expected failures use tuples.
 
| Check | Example | Result |
| --- | --- | --- |
| Integer overflow in arithmetic | `a : u8 = 255; a += 1;` | panic |
| Division by zero | `q := 10 / z;` with `z == 0` | panic |
| Index out of range, runtime index | `arr[i]` with `i == arr.len` | panic |
| Index out of range, literal index | `arr[4]` on `[4]s32` | compile error |
| Narrowing cast | `300 as u8` | `44`, no panic |
 
Not checked, and undefined behavior: dereferencing `nil`, using a freed pointer, and indexing through a raw pointer `p[i]`.
 
## Memory
 
Alan never allocates behind your back. Memory comes from the stack or from explicit calls, and whoever allocates it releases it.
 
### Stack memory
 
Local variables, arrays, and structs live on the stack and disappear at the end of their block. A pointer to one is valid only until then; the compiler is not required to detect a pointer that outlives it.
 
```
make_point :: || -> *Point {
  p := Point.{1, 2};
  return &p;          // bug: p is gone when the procedure returns
}
```
 
### Heap memory
 
The standard library provides `alloc :: |size: u64| -> *u8` and `free :: |p: *u8|`. Memory from `alloc` is not initialized. `free(nil)` does nothing.
 
```
e := alloc(size_of(Entity)) as *Entity;
defer free(e as *u8);
 
e.* = Entity.{id = 1, name = "hero"};
e.health += 10;
```
 
### Heap arrays
 
To allocate several values, multiply the size of one by their count, then index the resulting pointer.
 
```
count : s32 = 64;
bytes := size_of(Entity) * count as u64;
 
list := alloc(bytes) as *Entity;
defer free(list as *u8);
 
for i := 0; i < count; i += 1 {
  list[i] = Entity.{id = i};
}
```
 
## Files and scope
 
All files passed to the compiler form one program and share one scope. There are no imports, module names, or prefixes: a top-level name declared in any file is visible in every file by its plain name.
 
```
// vec.ln
Vec2 :: struct { x: f32; y: f32; }
length :: |v: Vec2| -> f32 { /* ... */ }
```
 
```
// main.ln
main :: || {
  v := Vec2.{x = 3, y = 4};
  l := length(v);
}
```
 
Each file is parsed on its own, so errors point to the right file and line. All top-level declarations are collected before any name is resolved, so files may refer to each other in any direction.
 
The same name declared in two files is an error:
 
```
// a.ln
count :: || -> s32 { return 1; }
 
// b.ln
count :: || -> s32 { return 2; }   // error: redeclaration
```
 
Linking the libraries that `extern` procedures come from is done by the build command, not by the language.
 
## Program structure
 
A program starts at the `main` procedure. `main` has no parameters. It either has no result, in which case the exit code is 0, or returns an `s32` exit code.
 
```
main :: || -> s32 {
  print("hello, Alan\n");   // print is declared in another file of the program
  return 0;
}
```
 
A source file contains only top-level declarations, in any order. The program must have exactly one `main`.
 
## Grammar
 
The grammar in EBNF: `{ x }` is zero or more, `[ x ]` is optional, terminals are quoted. Operator precedence is encoded by the expression rules.
 
```
program     = { decl } ;
 
decl        = IDENT ( "::" | ":" type ":" ) decl_value ;
decl_value  = "struct" "{" [ field { ";" field } [ ";" ] ] "}"
            | "enum" [ type ] "{" { IDENT [ "::" expr ] ";" } "}"
            | "extern" STRING signature ";"
            | signature block                    (* procedure *)
            | signature ";"                      (* procedure type *)
            | expr ";" ;                         (* literal only *)
field       = IDENT ":" type ;
 
signature   = ( "||" | "|" [ param { "," param } ] "|" ) [ "->" type ] ;
param       = [ IDENT ":" ] type ;               (* named in a procedure, unnamed in a type *)
 
type        = IDENT
            | "*" type
            | "[" INT "]" type
            | "[" "]" type
            | "(" type { "," type } ")"
            | "!"
            | signature ;
 
block       = "{" { stmt } "}" ;
stmt        = var_decl ";"
            | simple ";"
            | "return" [ expr ] ";"
            | "break" ";"
            | "continue" ";"
            | "defer" ( simple ";" | block )
            | if_stmt
            | case_stmt
            | "while" expr block
            | "for" [ var_decl | simple ] ";" [ expr ] ";" [ simple ] block
            | block ;
var_decl    = IDENT ( ":=" expr | ":" type [ "=" expr ] ) ;
if_stmt     = "if" expr block [ "else" ( if_stmt | block ) ] ;
case_stmt   = "case" expr "{" [ case_arm { "," case_arm } [ "," ] ] "}" [ "else" block ] ;
case_arm    = expr "->" block ;
simple      = expr [ assign_op expr ] ;
assign_op   = "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "&=" | "|=" | "^=" ;
 
expr        = and_expr { "||" and_expr } ;
and_expr    = cmp_expr { "&&" cmp_expr } ;
cmp_expr    = bor_expr [ cmp_op bor_expr ] ;
cmp_op      = "==" | "!=" | "<" | "<=" | ">" | ">=" ;
bor_expr    = bxor_expr { "|" bxor_expr } ;
bxor_expr   = band_expr { "^" band_expr } ;
band_expr   = shift_expr { "&" shift_expr } ;
shift_expr  = add_expr { ( "<<" | ">>" ) add_expr } ;
add_expr    = mul_expr { ( "+" | "-" ) mul_expr } ;
mul_expr    = cast_expr { ( "*" | "/" | "%" ) cast_expr } ;
cast_expr   = unary { "as" type } ;
unary       = ( "-" | "!" | "&" ) unary | postfix ;
postfix     = primary { "." IDENT
                      | ".*"
                      | "[" expr "]"
                      | "(" [ expr { "," expr } ] ")"
                      | ".{" [ init ] "}" } ;
init        = expr { "," expr } [ "," ]
            | IDENT "=" expr { "," IDENT "=" expr } [ "," ] ;
primary     = INT | FLOAT | CHAR | STRING | "true" | "false" | "nil"
            | IDENT
            | "size_of" "(" type ")"
            | ".[" [ expr { "," expr } [ "," ] ] "]"
            | ".(" expr { "," expr } ")"
            | "(" expr ")" ;
```
 
Notes for the parser:
 
- Two tokens of lookahead are enough. A statement starting with `IDENT` followed by `:=` or `:` is a declaration; anything else is an expression. A parameter starting with `IDENT :` is named.
- After `::` or `: T :`, the first token picks the kind: `struct`, `enum`, `extern`, `|` or `||` (a signature), or anything else (a literal). After a signature, `{` makes a procedure and `;` a procedure type.
- A type ends before a binary operator, so `n as f64 * 0.5` parses as `(n as f64) * 0.5`.
- `if`, `case`, `while`, and `for` read their condition up to the block's `{`. A struct literal uses `.{` and never ends the condition early.
 
## Example: pong
 
The program uses raylib through `extern` and shows most of the language. The game state lives in the local variable `g` in `main` and is passed down by pointer.
 
```
init_window :: extern "InitWindow" |width: s32, height: s32, title: *u8|;
window_should_close :: extern "WindowShouldClose" || -> bool;
draw_rectangle :: extern "DrawRectangle" |x: s32, y: s32, width: s32, height: s32, color: Color|;
is_key_down :: extern "IsKeyDown" |key: s32| -> bool;
begin_drawing :: extern "BeginDrawing" ||;
end_drawing :: extern "EndDrawing" ||;
clear_background :: extern "ClearBackground" |color: Color|;
close_window :: extern "CloseWindow" ||;
set_target_fps :: extern "SetTargetFPS" |fps: s32|;
 
Color :: struct {
  r: u8;
  g: u8;
  b: u8;
  a: u8
}
 
Paddle :: struct {
  x: s32;
  y: s32;
}
 
Ball :: struct {
  x:  s32;
  y:  s32;
  vx: s32;
  vy: s32;
}
 
Game :: struct {
  left:  Paddle;
  right: Paddle;
  ball:  Ball;
}
 
WHITE :: Color.{255, 255, 255, 255};
BLACK :: Color.{0, 0, 0, 255};
 
new_ball :: || -> Ball {
  return Ball.{x = 400, y = 225, vx = 4, vy = 3};
}
 
move_paddle :: |p: *Paddle, up: bool, down: bool| {
  if up   && p.*.y > 0   { p.*.y -= 5; }
  if down && p.*.y < 370 { p.*.y += 5; }
}
 
hits :: |p: *Paddle, b: *Ball| -> bool {
  return b.*.y > p.*.y && b.*.y < p.*.y + 80;
}
 
update_ball :: |g: *Game| {
  b := &g.*.ball;
  b.*.x += b.*.vx;
  b.*.y += b.*.vy;
 
  if b.*.y < 0 || b.*.y > 450 { b.*.vy = -b.*.vy; }
  if b.*.x < 30  && hits(&g.*.left, b)  { b.*.vx = 4; }
  if b.*.x > 770 && hits(&g.*.right, b) { b.*.vx = -4; }
  if b.*.x < 0 || b.*.x > 800 { b.* = new_ball(); }
}
 
update :: |g: *Game| {
  move_paddle(&g.*.left,  is_key_down(87),  is_key_down(83));   // W, S
  move_paddle(&g.*.right, is_key_down(265), is_key_down(264));  // UP, DOWN
  update_ball(g);
}
 
draw_paddle :: |p: *Paddle| {
  draw_rectangle(p.*.x, p.*.y, 10, 80, WHITE);
}
 
draw :: |g: *Game| {
  begin_drawing();
  clear_background(BLACK);
  draw_paddle(&g.*.left);
  draw_paddle(&g.*.right);
  draw_rectangle(g.*.ball.x - 5, g.*.ball.y - 5, 10, 10, WHITE);
  end_drawing();
}
 
main :: || {
  init_window(800, 450, "pong");
  defer close_window();
  set_target_fps(60);
 
  g := Game.{
    left  = Paddle.{x = 20,  y = 185},
    right = Paddle.{x = 770, y = 185},
    ball  = new_ball()
  };
 
  while !window_should_close() {
    update(&g);
    draw(&g);
  }
}
```
