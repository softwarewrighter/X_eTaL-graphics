# The skinned fixtures

Written by this repository's own code (`crates/graphics-gltf-write`):

| File         | What |
| ------------ | ---- |
| `tube.glb`   | a capped tube 1.2 meters tall, skinned to three joints in a row (base, bend at 0.4, tip at 0.8); each vertex weighted to the joints around its height, so it curves where one joint hands over to the next |
| `goblin.glb` | try-3D-modelling-engines' goblin (`../sculta/goblin_rig.glb`, MIT License, Copyright (c) 2026 Michael A Wright) made skinned: each part moved to where it stands at rest, weighted wholly to its own node, every node a joint bound where it stands at rest. Posed by the rows that pose the rigid goblin, it draws as that goblin does |

The tube is under this repository's license; the goblin keeps
try-3D-modelling-engines'. To write them again after changing the writer:

```sh
XETAL_GFX_FIXTURES=1 cargo test -p graphics-gltf --test skinned
```

then rebless the goldens that draw them (gltf-goblin-posed,
gltf-skinned-tube, skinning-pair) and look at them. gltf-goblin is the
rigid goblin's and is never reblessed from the skinned one.
