# ikigai-room

An explorable room over a knowledge graph, for [ikigai](https://github.com/ikigai-rs). You name a
focus (an entity, a URL that names one, or a term), and the room lays out what the graph holds
about it as linked views chosen by type: places on a map, periods on a timeline, concepts in a
hierarchy, the people and organizations involved, and the passages that support each of them, with
their attribution. Everything is a name under `urn:room:`.

The room is a module: it holds almost no state and reaches nothing by itself. A host mounts it
beside [ikigai-knowledge](https://github.com/ikigai-rs/ikigai-knowledge) (the graph, its passages
and its sources) and [ikigai-ui](https://github.com/ikigai-rs/ikigai-ui) (lenses, renderers and the
two faces, html and native).

What the room names:

- an **instance**: which sources, facets, perspectives and walk-throughs a deployment offers, as a
  configuration file, never code;
- a **facet**: a role (place, period, hierarchy, agent, passage, related), the lens that draws it,
  and a question that says whether the focus has anything for it. A facet with nothing to show is
  said in words ("No places: nothing here has coordinates"), never drawn empty;
- a **layout**: one arrangement of the facets that hold, by meaning (groups, an order, shared
  axes), never by pixel or camera position, so the same arrangement serves 2D linked views and a 3D
  room;
- a **perspective**: a declared mapping and ordering applied over a source's own vocabulary, so the
  same subject can be seen in more than one way, and two perspectives side by side;
- a **walk-through**: a published, versioned list of waypoints (a focus, a context, what to
  highlight, the narration), that anyone can fork;
- **overlays**: notes, corrections and links as Web Annotations in named graphs, each attributed,
  layered into a view and never into the cached graph;
- **playback** and **zoom**: subject time stepped as ordinary frames, and broader or narrower
  questions about the focus.

Every view is a query, and every visual channel encodes a stated variable: a renderer that cannot
say what its height or color means is refused. Sources are swappable through knowledge's source
declarations: an encyclopedia, a project's work ledger, an org chart, a supply chain.

Status: scaffold. This page describes the design. Nothing is built and nothing is published.

## License

MIT OR Apache-2.0.
