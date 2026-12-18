> **Archived.** This is the original 2019–2021 version of the Krebs Project, kept as-is for
> the record. It's superseded by [krebs_project](https://github.com/tornarak/krebs_project).
> Nothing here is maintained, and much of it targets 32-bit Windows and game builds from 2020.
> Song lyrics that used to sit in file headers have been removed. Everything else is as it was.

# Krebs Project

From [Wiktionary](https://en.wiktionary.org/wiki/Krebs#German):

> **Krebs** /kʁeːps/ *m* (*genitive* Krebses, *plural* Krebse)
> 
> 1. **crab**
> 2. **cancer (disease)**

This is a collection of small code projects I've worked on over the past few months, centered around memory models, pattern matching, game hacks, struct representations, and questionable ergonomics. The name is an allusion to Rust's adorable crab mascot, [Ferris](https://www.rustacean.net/), as well as cancer, which the code resembles.

**Primary Languages:** Rust, Elixir

**Secondary Languages:** C++, C#

# Libkrebs

**Languages: Rust**

A library that consists of three things:

- An interface with the Windows API that allows you to read another process's memory and the layout thereof
- Faculties for creating byte-based "patterns" and scanning for them in a buffer of bytes (for instance, a raw chunk of memory read from another process with the aforementioned interface)
- Rust representations of common C++ data structures that allow you to turn them into scan patterns

## Tests

### C++ Integration Test

**Languages: Rust, C++**

A basic test of Libkrebs' functionality. Creates a simple C++ process, and uses Libkrebs to find the location of a string and a byte array in said process's memory.

### Assault Krebs

**Languages: Rust**

A simple hack for the game [AssaultCube](https://assault.cubers.net/) that can read and write the game state. This is essentially the "Hello, World" of game hacking - AssaultCube is abandoned and has no security, so introductory game hacking tutorials often use it for didactic purposes.

## Yeet Engine

**Languages: Rust**

A bare-bones memory scanner that combines most of Libkrebs into a cohesive unit. It allows you to attach to a process and scan various parts of its memory (such as the loaded executable and the heap). As the name suggests, it has functionality similar to [Cheat Engine](https://cheatengine.org/).

## Elixir Bindings

**Languages: Rust, Elixir**

Direct Elixir bindings to some of Libkrebs and Yeet Engine's functionality.

# Kreblox

**Languages: Rust**

Libkrebs-based libraries for attaching to the [Roblox game client](https://developer.roblox.com/en-us/). I chose the Roblox client because:

1. It's written in Visual C++.
2. It uses most of the "tricky" data structures (like strings and vectors).
3. The binary is very well secured by VMProtect and an integrity checker. The Libkrebs approach renders these precautions totally useless.
4. Its data model is public, and I have a lot of experience with it from writing scripts when I was a kid.

## Aleph

**Languages: Rust, C#**

A basic Roblox wallhack / game-state-inspector. I shit this one out with haste, because it was intended as a proof-of-concept and conclusion to the project more than anything else. It's split into a "server" (Rust) that reads the game state and a "client" (C# WinForms) that displays the overlay; player positions are sent locally over HTTP. 

# Rekto

**Languages: Elixir**

A library inspired by [Ecto](https://github.com/elixir-ecto/ecto/) that allows you to create "schemas" that map binary (C-like) structs to Elixir's map-like structs. Essentially takes a whole bunch of tedious things that I was doing both implicitly and explicitly while developing Kreblox, and handles them automatically, with some nice touches such as automatic sanity checks, transformations, and handling of "garbage" bytes between fields.

## Cancex

**Languages: Elixir**

The final, most cancerous chapter in the Krebs saga. Implements a Libkrebs-based "repo" for Rekto to work on, so that you can query another process's memory for data structures as if it was a database. I reimplemented much of Kreblox on top of this repo model to show that it was as viable as its Rust equivalent. It works (sometimes), but it's about as straightforward and ergonomic as driving a car by licking the steering wheel.