//! graphics: GPU drawing for X_eTaL programs. Each function wraps one
//! operation of graphics-ops; resources are Int ids, data arrives as
//! numeric arrays, and every failure is an ABI error with a message
//! (InvalidArgument for what the program passed, ExtensionFailure for
//! the GPU), never a panic. One graphics is open at a time. A target
//! may be shown in a window, which needs a host that serves the main
//! thread with this package linked in (xetal-xg, host/).

mod instances;
mod make;
mod setup;
mod view;
mod window;

use instances::{glow, instances, instances_set, material, transforms};
use make::{flat, grid, mesh, sprites, sprites_set, target};
use setup::{capabilities, metrics, open, release};
use view::{camera, eye, fog, orbit, render, save};
use window::{controls, next, window};
use xetal_ext_graphics_input as input;
use xetal_ext_graphics_stage::{
    ambient, at, lights, post, relight, shadows, sky, skylight, spray, sun,
};
use xetal_ext_graphics_state as state;
use xetal_ext_graphics_trees::{gltf, node, pose, rest, tree};

xetal_ext_sdk::xetal_extension! {
    name: "graphics",
    version: env!("CARGO_PKG_VERSION"),
    functions: {
        open: 1, "Char -> Char", "open backend (auto, metal, vulkan, dx12, gl): the GPU, replacing any open one; the backend opened.";
        capabilities: 0, "Unit -> Char", "The GPU's optional features, by name, a space between.";
        metrics: 0, "Unit -> Int", "frames rendered, the last frame's draw calls and bytes uploaded, resources live.";
        release: 1, "Num a => a -> Int", "release id: free the resource (a window closes); the id is refused from now on.";
        target: 1, "Num a => a -> Int", "target width height: an offscreen target; its id.";
        flat: 1, "Num a => a -> Int", "flat vertices (3n by 5: x y in clip space, red green blue): flat triangles; their id.";
        mesh: 2, "(Num a, Num b) => a -> b -> Int", "vertices (n by 12: x y z, normal, red green blue, u v, layer) mesh indices (3m): a lit mesh; its id.";
        grid: 2, "(Num a, Num b) => a -> b -> Int", "light (0 to 1: one, or depth by width) grid codes (depth by width: 0 open, 1 to 4 a wall material): a grid level; its id.";
        sprites: 1, "Num a => a -> Int", "sprites places (n by 3: x z kind; 0 lamp, 1 barrel, 2 plant): sprites standing on the floor; their id.";
        sprites_set: 2, "(Num a, Num b) => a -> b -> Int", "id sprites_set places (n by 3): replace the sprites, keeping the id.";
        instances: 2, "(Num a, Num b) => a -> b -> Int", "mesh instances rows (n by 8: x y z, yaw, scale, red green blue): the lit mesh drawn at each row's place in one draw; their id.";
        transforms: 2, "(Num a, Num b) => a -> b -> Int", "mesh transforms rows (n by 13: x y z, a quaternion qx qy qz qw, scales sx sy sz, red green blue): the lit mesh drawn at each row's place, scaled, turned and moved, in one draw; their id.";
        instances_set: 2, "(Num a, Num b) => a -> b -> Int", "(set first) instances_set rows (m by 8, or by 13 for a set of transforms): rows first to first+m-1 (from 0) rewritten in place; the set's id.";
        tree: 2, "(Num a, Num b) => a -> b -> Int", "nodes (n by 2: a lit mesh id or 0, the parent from 1 or 0; a parent before its children) tree rows (n by 13, a rest transform as for transforms; or n by 20, then a joint: axis x y z, pivot x y z, rest angle): parts carried by their parents, a draw a mesh; its id.";
        pose: 2, "(Num a, Num b) => a -> b -> Int", "tree pose values (an angle a joint, degrees, in node order; or n by 13, a local transform a node): the tree posed for the next frame; its id.";
        gltf: 1, "Char -> Int", "gltf path: the glTF 2.0 binary (GLB) at path as a tree, a node a glTF node (parents first) with its name and rest transform, each mesh loaded once, colored and lit by its materials (base color, emissive); its id. Textures and skins are not supported yet.";
        node: 2, "Num a => a -> Char -> Int", "tree node name: the first node of the tree with that name, counted from 1 as parents are.";
        rest: 1, "Num a => a -> Float", "rest tree: the tree's rest transforms, n by 13 (a local row a node), the rows a pose by rows starts from.";
        material: 2, "(Num a, Num b) => a -> b -> Int", "id material metallic roughness [alpha]: glTF's metal-roughness for the lit mesh, grid or set of instances (each 0 to 1); below alpha 1 it is drawn blended, after the opaque things, the farthest first; the id.";
        glow: 2, "(Num a, Num b) => a -> b -> Int", "id glow r g b: light the lit mesh, grid or set of instances gives off (a set's times each row's color), added after lighting and before fog; 0 0 0 none; the id.";
        lights: 1, "Num a => a -> Int", "lights rows (n by 7: x y z radius r g b; none is allowed): a set of point lights, each fading to nothing at its radius (meters); a frame drawn with it in its items is lit by them through clustered forward shading (at most one set a frame); its id.";
        relight: 2, "(Num a, Num b) => a -> b -> Int", "set relight rows (n by 7): the set's lights replaced (as many as given); the set's id.";
        sun: 2, "(Num a, Num b) => a -> b -> Int", "set sun strength: how strong the sun is in frames lit by the set (1 full, as without lights; 0 out); the set's id.";
        shadows: 2, "(Num a, Num b) => a -> b -> Int", "set shadows (sun casters): whether the sun casts shadows in frames the set lights (1 or 0), and how many of its lights do, the first ones (0 to 8); the set's id.";
        ambient: 2, "(Num a, Num b) => a -> b -> Int", "set ambient strength: how strong the light from all around is in frames the set lights (a white light's, 0.15 unless set, 0 for night; with a sky lighting them, how much of its light); the set's id.";
        skylight: 2, "(Num a, Num b) => a -> b -> Int", "set skylight sky: the things the set lights are lit by the sky all around them, diffuse and reflected by their roughness (image-based lighting; 0: by a white light again); the set's id.";
        sky: 1, "Num a => a -> Int", "sky colors (9: zenith, horizon, ground, r g b each, linear): a sky drawn behind everything, with the sun where the lights' sun is; its id.";
        spray: 1, "Num a => a -> Int", "spray emitter (13: x y z rate life speed spread gravity size r g b alpha): particles born at the rate (a second), living life seconds, thrown at the speed within the spread (0 straight up, 1 anywhere above), pulled down by gravity (below 0, lifted), growing from the size, fading from alpha; drawn added to what is behind, at time 0; its id.";
        at: 2, "(Num a, Num b) => a -> b -> Int", "spray at seconds: the spray as it is that long after it started (the same time draws the same particles); its id.";
        post: 2, "(Num a, Num b) => a -> b -> Int", "target post (exposure bloom occlusion): the target's frames finished from now on: drawn in high dynamic range, darkened by ambient occlusion (0 to 1), mixed with their bloom (0 to 1: 0.04 a halo), scaled by the exposure (more than 0) and tonemapped; without, copied as drawn; the target's id.";
        camera: 0, "Unit -> Int", "A camera (the cube's view, no fog); its id.";
        orbit: 2, "(Num a, Num b) => a -> b -> Int", "camera orbit degrees: the cube's view, turned about the vertical.";
        eye: 2, "(Num a, Num b) => a -> b -> Int", "camera eye x y z yaw pitch: a first-person camera (meters, degrees).";
        fog: 2, "(Num a, Num b) => a -> b -> Int", "camera fog density: fog toward the background (0 none).";
        render: 2, "(Num a, Num b) => a -> b -> Int", "(target camera) render items: clear the target and draw the items (meshes, grids, sprites, instances, trees, skies, sprays; a set of lights lights them) in order; the draw calls made.";
        save: 2, "Num a => a -> Char -> Int", "target save path: the target's last frame as a PNG.";
        window: 2, "Num a => Char -> a -> Int", "title window width height: a target shown in a window that size (points); its id. Release it to close.";
        next: 1, "Num a => a -> Char", "window next: the next event (frame, key NAME, click left|right X Y, resize W H, close), waiting at most until the next frame.";
        controls: 1, "Num a => a -> Float", "window controls: the mouse dragged since last asked (x y), then 1 or 0 for each key held: w a s d space shift left right up down.";
    }
}
