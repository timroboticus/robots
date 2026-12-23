//! The warehouse: pick up, carry over obstacles, put down. Not built yet.
//!
//! A station is a `fn(&mut Builder)` with a line in `KINDS`: boxes go to `station.blocks` through the builder,
//! things that move to `station.loose` as in `moving.rs`, and `Arena::spawn` puts both into the world.
