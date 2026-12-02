Host: super.local. Textures (Saga 2b step 2).
- graphics-image: mipmap generation (box filter, sRGB-correct averaging) and a procedural, original texture set (e.g. brick, stone, planks, checker) generated in code so no third-party asset is needed; unit tests first.
- graphics-wgpu/scenes: textures uploaded with all mip levels, samplers nearest (pixel art) and linear with mipmaps; vertices gain UVs; the walk scene's floor and walls textured; a textured-cube or texture-sampling golden at a fixed camera, looked at before committing.
- A way to pick nearest vs linear filtering (a CLI flag or scene option) shown in the help.
- Check offscreen on Metal and Vulkan (KosmicKrisp); record in docs/platforms.md. Then the saga pauses: Saga 2 (the bridge) or more Saga 2b steps, as the user decides.
