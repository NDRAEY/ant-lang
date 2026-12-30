THIS=$(realpath .)

cd ../../std
bash build.sh

cd ../compiler

cargo run -- ../std/alloc.ant ../std/io.ant ../std/vec.ant $THIS/example.ant --linker-flags="../std/intrinsics.o"  -o $THIS/example
