THIS=$(realpath .)

cd ../../std
bash build.sh

env -C ../../../compiler cargo run -- ../std/alloc.ant ../std/io.ant ../std/fs.ant $THIS/example.ant --linker-flags="../std/intrinsics.c.o"  -o $THIS/example
