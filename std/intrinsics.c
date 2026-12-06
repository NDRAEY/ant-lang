#include <stdio.h>
#include <stdint.h>
#include <sys/types.h>

void print_i32(int32_t x) {
    printf("%d\n", x);
}

void print_str(char* a) {
    printf("%s", a);
}

int sum(int a, int b, int c) {
    if (c) {
        return a + b;
    } else {

    }
}
