#!/usr/bin/env python3
"""Print timestamped Herdr observations without logging session paths or titles."""

import json
import subprocess
import time
from datetime import datetime, timezone

previous = None
try:
    while True:
        response = json.loads(subprocess.check_output(["herdr", "--session", "default", "agent", "list"], timeout=8))
        panes = {a["pane_id"]: [a["agent_status"], a.get("completion_seq"), a["focused"]]
                 for a in response["result"]["agents"]}
        if panes != previous:
            print(json.dumps({"at": datetime.now(timezone.utc).isoformat(), "panes": panes}), flush=True)
            previous = panes
        time.sleep(0.5)
except KeyboardInterrupt:
    pass
