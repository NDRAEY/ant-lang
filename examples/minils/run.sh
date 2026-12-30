THIS=$(realpath .)

env -C ../../compiler cargo run -- ../std/fs.ant ../std/io.ant ../std/alloc.ant $THIS/example.ant -o $THIS/minils --linker-flags="$(realpath ../../std/intrinsics.c.o)"
