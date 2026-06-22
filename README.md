# IRead - Info Reader
 - I find that `cat` and `ls` are just sometimes too tedious to switch between, since you have to test if something is a directory and all that stuff.
 - My solution is just to check it automatically. 
 - Although it has a couple shortcomings, IRead lets you view metadata, file contents, and directory contents in one command!
 - It's also pretty easy to modify, so you can customize it to your liking. 
 - IRead comes with fancy colors too!
 - IRead should work on all linux systems. (BSD, MacOS, and musl systems haven't been tested, most likely you only need to recompile)
 - IRead can follow symlinks.
## Installation
 - Currently, no package managers support IRead.
 - You can use `rustc src/main.rs -o iread` or grab it from releases and install it to `/usr/bin/iread`. 
 - You _can_ use `cargo run` or `cargo build`, but it's more tedious.
## Use
 - All you have to do is `iread <file/directory>`
