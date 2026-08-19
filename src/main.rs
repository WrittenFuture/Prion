use crate::engine_loop::EngineLoop;

mod boiler_plate;
mod ecs;
mod spaces;
mod engine_loop;
mod sdl2;

fn main() {
    // hand control to the program
   let mut engine_loop = EngineLoop::new();
   engine_loop.start_engine_loop();

}
