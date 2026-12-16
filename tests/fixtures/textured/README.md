# The textured fixture

`textured.glb` is written by this repository's own code
(`crates/graphics-gltf/tests/write/`), every byte from formulas there,
so it is under this repository's license. It holds a cube with every
texture map glTF has (a checker base color; occlusion, roughness and
metallic packed in one image; a glowing ring as a JPEG emissive map; a
dome a cell as a normal map) and no tangents, and a panel with its
tangents and the normal map alone at a scale of 0.6.

To write it again after changing the writer:

```sh
XETAL_GFX_FIXTURES=1 cargo test -p graphics-gltf --test textured
```

then rebless the goldens that draw it (gltf-textured) and look at them.
