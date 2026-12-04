# instancing (Saga 3): arrays of instances, measured

Goal: the array language's advantage, measured. Demo `03-instancing`:
100 to 100,000 cubes from transform arrays computed in X_eTaL, one
instanced draw per mesh; instance buffers changed in place and in
part; `graphics-bench` with recorded environments, run from X_eTaL and
from Rust, on super.local (Metal, KosmicKrisp) and the Arch machine
(Vulkan on NVIDIA, GL, lavapipe). Windows and Android stay deferred.

Governing decisions: docs/plan.md P1-P12 and the Saga 2
retrospective. docs/bridge-cost.md is the starting point: about
100,000 calls a second and 7.3 million Floats a second over the text
bridge, so arrays go in few calls and are changed in part. X_eTaL and
X_eTaL-extensions stay at their pins (CLAUDE.md rule 9); needs go in
docs/xetal-asks.md. Host: super.local unless a step says otherwise.

Every step: TDD, the minimal checks in CLAUDE.md, a CHANGES.md line,
commit, agentrail complete. Steps that need the user's decision stop
and ask.
