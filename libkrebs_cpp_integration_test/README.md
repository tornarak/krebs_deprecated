# C++ integration test

Small manual test to see if the siggy generator works good.

(spoiler alert: yes)

# Usage

* Build and run the C++ program (x86, release mode). It will prompt you for the string address.
* Find the program's PID with task manager.
* Run the Rust program and feed in the C++ program's PID.
* Wait...
* It should find the matched value in at least one block. Feed it into the C++ program.
* The C++ program should output "correct".
* Congrats! You're officially a 1337 H4X0R!