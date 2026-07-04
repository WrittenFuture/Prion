mod boiler_plate;
mod ecs;
mod spaces;
mod engine_loop;


fn main() {
    // hand control to the program
   engine_loop::start_engine_loop();
}
