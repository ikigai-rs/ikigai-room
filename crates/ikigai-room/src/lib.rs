//! An explorable room over a knowledge graph, under `urn:room:`.
//!
//! A scaffold. This crate will name an instance, its facets, the layout of a focus (an
//! arrangement by meaning, never by pixels), perspectives, walk-throughs with published versions
//! and forks, overlays, playback frames and side-by-side comparisons, as alias rules and
//! compositions over the graph a knowledge source already holds. Its own state is the few atoms
//! a composition cannot be: walk-through drafts, versions and their published pointer, and
//! overlay graphs. It parses no format and reaches no file, socket or process of its own: a host
//! mounts it and binds what it reads.
#![forbid(unsafe_code)]
