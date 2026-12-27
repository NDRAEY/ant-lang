cd ../../compiler
cargo run ../examples/raylib/example.ant --linker-flags="../examples/raylib/raylib/lib/libraylib.a -lm -lX11 -o ./example"
