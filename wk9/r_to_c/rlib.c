#include <stdio.h>
#include "rlib.h"

int call_rust_indirectly(int a) {
    printf("c: calling a rust function with the argument %d\n", a);

    return r_mystery_function(a);
}