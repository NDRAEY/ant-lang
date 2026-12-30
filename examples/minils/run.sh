THIS_DIR=$(realpath .)

env -C ../../compiler cargo run -- ../std/fs.ant ../std/io.ant ../std/alloc.ant $THIS_DIR/example.ant -o $THIS_DIR/minils --linker-flags="$(realpath ../../std/intrinsics.c.o)"
