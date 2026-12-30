THIS=$(realpath .)

cd ../../std
bash build.sh

cd ../compiler

cargo run -- ../std/alloc.ant ../std/io.ant ../std/string.ant $THIS/example.ant --linker-flags="../std/intrinsics.c.o"  -o $THIS/example
