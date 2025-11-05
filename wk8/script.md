# IT'S Time TO JUSTIFY THE LANGUAGE

- Concurrency: Multiple, independent streams of instructions executed in undetermined order

- The Threading model of concurrency
-- When a the OS starts a program, it create a Process
-- Each process is a completely seperate collection of compute resources, like memory
--- (Although they can communicate through stdinput, filesystem, ect)
-- Each process has control of a number of threads
--- This includes the main thread
-- Each thread contains an independent stream of instructions, a state
-- and (potentially shared) resources
-- The operating system decides when to stop the execution of one thread, so that another may start
--- This is called Preemptive concurrency
-- In Rust. threads a purly logical. Not necessarily gaurenteed to run in paralell.
-- Some programming languages provide fibres. Which are threads but implemented in user-space
-- Rust (and C) primarily use this model of concurency.

- Async Model of concurency
-- Many functions return a Future, which can be polled to show whether the function has been completed.
-- Futures are `awaited`. The awaiting thread 'gives up' its resources to another thread/fibre. The Future is
  polled some time in the future to determine whether or not to give execution back to the awaiting thread.
--- This is called Cooperative concurrency

-Spawning threads
--std::thread
--std::scope (thread but arguably better)
-Sync primatives
-- Atomics
-- Mutex
-- Arc
-- RwLock (Mutex++)
