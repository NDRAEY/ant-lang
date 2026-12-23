cd ../../compiler
cargo run ../examples/raylib/example.ant  --emit ir --linker-flags ../examples/raylib/raylib/lib/libraylib.a -lm -lX11
