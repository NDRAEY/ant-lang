THIS=$(realpath .)

cd ../../std
bash build.sh

env -C ../compiler cargo run -- ../std/alloc.ant ../std/io.ant ../std/fs.ant ../examples/read_file/example.ant  --linker-flags="../std/intrinsics.c.o -o $THIS/example"
