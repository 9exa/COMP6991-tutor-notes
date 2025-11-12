#include<stdlib.h>
#include<stdbool.h>

typedef struct Payload {
    char *name;
    int id;
    int len;
} Payload;

Payload mystery_c_function(int x) {
    char *name = malloc(sizeof(char) * 6);
    for (int i = 0; i < 5; i++) {
        name[i] = (char)x + '0';
    }

    Payload p;
    p.name = name;
    p.id = 0;
    p.len = 6;

    return p;
}