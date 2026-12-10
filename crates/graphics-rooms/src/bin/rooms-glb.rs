//! Write the GLB a rooms map makes: rooms-glb MAP GLB (just rooms-glb
//! runs it for levels/rooms.map).

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [map, glb] = &args[..] else {
        eprintln!("usage: rooms-glb MAP GLB");
        return ExitCode::from(2);
    };
    let made = std::fs::read_to_string(map)
        .map_err(|e| format!("{map}: {e}"))
        .and_then(|text| graphics_rooms::RoomMap::parse(&text).map_err(|e| format!("{map}: {e}")))
        .and_then(|rooms| {
            let bytes = graphics_rooms::rooms_glb(&rooms);
            std::fs::write(glb, &bytes).map_err(|e| format!("{glb}: {e}"))?;
            Ok(bytes.len())
        });
    match made {
        Ok(n) => {
            println!("{glb}: {n} bytes");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("rooms-glb: {e}");
            ExitCode::FAILURE
        }
    }
}
