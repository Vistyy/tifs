# Read the tray

## Sub-features

- Waiting, finished, working, and clear, including mixed snapshots.

## How to get to it (user POV)

Glance at the mark near the clock or in the overflow. Hover for counts. Visit the agent in Herdr to continue the conversation.

## Driving it with Explorer

Preconditions: one verified Tifs instance and a working connection. Start the independent observer.

- Start a real turn on a test-owned agent. With at least one `working` agent and no `done` or `blocked` agents, expect a muted yellow dot and a tooltip such as `1 working`. While it continues, a separate `done` or `blocked` agent must take priority.
- Let a real turn finish in a background tab. With no blocked panes, compare Herdr's `done` panes with the finished count and sage dot. Hover over the icon and observe the tooltip, not just its accessibility label.
- Visit the finished tab. When the same completion becomes `idle`, it no longer counts. Expect a hollow ring only when **no** pane is working, done, or blocked.
- Let a test agent pause for genuine input. While Herdr says `blocked`, expect the dusty red square. With both states present, verify both counts in the label. Respond through the terminal and check the new snapshot.

## Gotchas

Tifs samples every two seconds; short-lived states may never appear. The tray mirrors current state, not completion history. Preserve evidence of natural transitions if the only available agents belong to the user. Report a blocked case you couldn't safely reach.
