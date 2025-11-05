# Traits (But like actually this time)

Polymorphism. As a concept: calling the same functions (interface) on different types of data (concrete types)
- method 1: enums
-- Inflexible. Cannot expand it to new types
-- Simlple and easy. Interface behavior is all documented in one type. No memory nonesece when using in collections. Easy acces to concrete types (downcasting)
- method 2: traits
-- A contract with the compiler. "This type will have functions associated that take in these value and return these other values"
-- Their main strength is the can be used to construct generic functions/structs and even other traits
--- Generics can have trait bounds to allow for functionality for thegeneric types impl
-- What actually happens when you put your concrete type in a generic? (static dispatch)
-- If you want to use multiple concrete types in a single collection. You need to use a smartpointer to a `dyn TInter` (dynamic dispatch)

-- Cool trait bound stuff
--- Associated types: Very useful.
--- Provided methods. (default function)
--- methos that only apply if the concrete type has other traits
--- "Child" traits. Requiring that a type impl a trait to be able to impl another trait
--- "Super" trait. Automatically impling trait Base for all things that impl trait Derived. An alternative to OOP?
--- You can imple your own traits on foriegn types


-- The actual lab

