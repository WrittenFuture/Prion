use crate::boiler_plate::wgpu::app::App;
use crate::ecs::base_entity::Name;
use crate::ecs::base_entity::Transform;
use crate::ecs::ecs::ECS;
use winit::event_loop::EventLoop;
use crate::boiler_plate::input_handler::InputHandler;

pub struct EngineLoop{
    ecs: ECS,
    app: App,

    //TODO: include a space to load first
}

impl EngineLoop{

    pub fn new() -> EngineLoop
    {
        let mut ecs = ECS::new();
        let mut app = App::new();

        EngineLoop
        {
            ecs,
            app,
        }
    }
    pub fn start_engine_loop(&mut self)  -> Result<(), Box<dyn std::error::Error>> {

        self.ecs.init_ecs();

        let test_transform = Transform::new();
        let test_name = Name::new("prion item one".to_string());

        self.ecs.new_entity_component::<Transform>(0, test_transform);
        self.ecs.new_entity_component::<Name>(0, test_name);

        self.ecs.describe::<Transform>(0);

        env_logger::init();

        let event_loop = EventLoop::with_user_event().build()?;
        event_loop.run_app(&mut self.app)?;

        println!("Starting engine loop...");

        println!("Quitting...");
        Ok(())

    }

    pub fn engine_frame(&mut self)
    {
        loop
        {
            let should_quit: &bool = self.app.get_input_handler_mut().should_quit();
            if *should_quit {
                break;
            }
        }

        self.app.get_input_handler_mut().propagate();
    }

}
