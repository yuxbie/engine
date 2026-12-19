
### Completion acceptance

rustudio v0.10.4 gives suggestions priority over indentation and supports replacing the word through its suffix. Sentez uses replacement, keeping paired quotes and punctuation. The `Pa` class list is ranked alphabetically within a score; Tab takes the highlighted row, not a hard-coded class.

Before the fix 11/15 headless input cases failed. The click handler took the popup even on frames without a click, so the next Tab indented instead. Keyboard acceptance also happened after Source synchronization; a subsequent frame could reload stale Source. Process events in order, keep the list until dismissal or selection, update Source and analysis immediately and isolate acceptance from the 600 ms typing undo group. Control text is filtered independently from key presses.
