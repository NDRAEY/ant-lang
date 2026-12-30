#include <asm-generic/errno-base.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <errno.h>

void flush() {
    fflush(stdout);
}

void print_u8(uint8_t num) {
    printf("%d", num);
}

void print_u16(uint16_t num) {
    printf("%d", num);
}

void print_u32(uint32_t num) {
    printf("%d", num);
}

void print_u64(uint64_t num) {
    printf("%ld", num);
}

void print_s8(int8_t num) {
    printf("%d", num);
}

void print_s16(int16_t num) {
    printf("%d", num);
}

void print_s32(int32_t num) {
    printf("%d", num);
}

void print_s64(int64_t num) {
    printf("%ld", num);
}


void print_f32(float num) {
    printf("%f", num);
}

void print_f64(double num) {
    printf("%f", num);
}

void print_char(char ch) {
    putchar(ch);
}

void print(char* text) {
    printf("%s", text);
}

void println(char* text) {
    printf("%s\n", text);
}

void eprint(char* text) {
    fprintf(stderr, "%s", text);
}

void eprintln(char* text) {
    eprint(text);
    eprint("\n");
}

void* _alloc(uint64_t size) {
    return malloc(size);
}

void _free(void* ptr) {
    return free(ptr);
}

void* _realloc(void* ptr, uint64_t size) {
    return realloc(ptr, size);
}

void _memcpy(void* dest, void* src, uint64_t n) {
    memcpy(dest, src, n);
}

typedef enum {
    OK,
    NO_MEMORY,
    NOT_FOUND,
    NO_PERMISSION,
    UNKNOWN_ERROR
} File_Error;

File_Error _ferror() {
    switch (errno) {
        case ENOENT:
            return NOT_FOUND;
        case ENOMEM:
            return NO_MEMORY;
        case EACCES:
            return NO_PERMISSION;
        default:
            return UNKNOWN_ERROR;
    }
}
