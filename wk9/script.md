Guys I got I problem. I love singletons
- Can you help me make a global variable?
- Make a static mut counter or something
- Singletons can be valid patterns. But like many other patterns Rusts
    Referencing model can't reason about them in a way to make them safe.
    So it justs dissallows it.
- Why are singletons unsafe
Problem: really basic stuff is not safe. Thats what the `unsafe` block is for.

code written in an `unsafe` block is only safe when run undercertain conditions
- Put a Safe because... comment

Go through the 5 superpowers
- Give an example for pointers
- Give an example for unions
Call unsafe functions huh?
- Functions marked with `unsafe` must be called in an `unsafe` block (with the safe because comments...)
- `unsafe` functions must have have the conditions of their use in a Safety comment above
Same with `unsafe trait`s and `unsafe` `impls`

Keep unsafe blocks brief. Try to only wrap unsafe calls/operations in them

9 times outta 10 when you think "This would be way easier with a pointer" it's usually not worth it. `unsafe` code can infect safe code. easy example is 
`unsafe { std::mem::transmute }`.

### Other main usage for unsafe
FFI Baby. 
Rust has not taken over the world we need to writ code that can call/be called by other languages. The main of is C.

Rust stores it's structs and functions in a way that is optimal for Rust but incomprehensible in C.
- Like name mangling
- and vica versa
Use the `extern "C"` syntax.
Show off prepared exampls
- call c in rust
- call rust in c
- call rust in python?

Intro duce workshop. Your task is to read from a file and parse it into ints strings ect,but only functions from the c standard library