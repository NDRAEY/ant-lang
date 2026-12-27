#!/bin/sh

INTRINSICS=(intrinsics.c)

for file in ${INTRINSICS[*]}
do
    echo "[std] Building $file"
    gcc -c "$file" -o "$file.o"
done
