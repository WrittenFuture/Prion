
use crate::boiler_plate::window::Window;
use crate::boiler_plate::input_handler::InputHandler;
use crate::ecs::base_entity::Transform;
use crate::ecs::base_entity::Name;
use crate::spaces::test_level::TestLevel;

pub fn start_engine_loop() {
    println!("Hello, world!");

    let name = Some("Prion");

    let mut window = Window::new(800, 600, name);
    let mut input_handler = InputHandler::new();

    let mut debug_level = TestLevel::new();
    debug_level.init_level();

    let test_transform = Transform::new();
    let test_name = Name::new("prion item one".to_string());

    debug_level.new_entity_component::<Transform>(0, test_transform);
    debug_level.new_entity_component::<Name>(0, test_name);

    debug_level.describe::<Transform>(0);

    println!("Starting engine loop...");

    loop {

        {
            let should_quit:&bool = input_handler.should_quit();
            if *should_quit {break;}
        }

        window.window_frame(&mut input_handler);
        input_handler.propagate();

    }

    println!("Quitting...");
}
