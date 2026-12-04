# JJ's Fun Library of Things (LoT)

## Project overview

The `lib.rs` package is a reusable library for game mechanics and other general-purpose
utilities, such as testing tools or non-game functionality. The `main.rs` application provides
a simple cross-platform interface for desktop and mobile where users can play the games from lib.rs without ads
or distractions.

## Design goals

The game modules prioritize compact memory representations first, with speed kept as a close
second priority. Chess uses packed piece codes and Tic-Tac-Toe uses a single 32-bit state.