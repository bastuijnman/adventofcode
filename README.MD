# Advent of Code

Contains solutions to advent of code challenge, each day is represented by it's own project/package/whatever within the folder of the year.

Challenge is to use a new language each year.

## Years

### 2015: Haskell & Rust

Gave up on Haskell after day 5

Haskell answers are compiled using:
```
ghc answer.hs
```

Rust answers are compiled & ran using:
```
cargo run input.txt
```

### 2020: Rust
All answer programs are compiled using
```
rustc answer.rs --out-dir target -O
```
or 
```
cargo build/run
```
when using external packages.

### 2021: C
All answer programs are compiled using

```
gcc -o answer answer.c
```

from inside the folder for the specific day. Afterwards you can just run the binary.

### 2022: javascript
Any answer program can be ran by running `node answer.js`

### 2023: Rust
All answer programs can be ran by running `cargo run input.txt` from the folder of each respective day

### 2024: Go
TODO

### 2025: Typescript
TODO

### 2026: PHP
Back to my roots. All answers can be ran by `php answer.php input.txt`
