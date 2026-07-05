use crate::boiler_plate::wgpu::app::App;
use crate::ecs::base_entity::Name;
use crate::ecs::base_entity::Transform;
use crate::ecs::sprite_renderer::SpriteRenderer;
use crate::ecs::ecs::ECS;
use winit::event_loop::EventLoop;

pub struct EngineLoop{
    app: App,

    //TODO: include a space to load first
}

impl EngineLoop{

    pub fn new() -> EngineLoop
    {
        EngineLoop
        {
            app: App::new(ECS::new()),
        }
    }
    pub fn start_engine_loop(&mut self)  -> Result<(), Box<dyn std::error::Error>> {

        self.app.get_ecs_mut().init_ecs();

        let test_transform = Transform::new();
        let test_name = Name::new("prion item one".to_string());
        let test_sprite_renderer = SpriteRenderer::new();

        self.app.get_ecs_mut().new_entity_component::<Transform>(0, test_transform);
        self.app.get_ecs_mut().new_entity_component::<Name>(0, test_name);
        self.app.get_ecs_mut().new_entity_component::<SpriteRenderer>(0, test_sprite_renderer);

        self.app.get_ecs_mut().describe::<Transform>(0);
        self.app.get_ecs_mut().describe::<SpriteRenderer>(0);
        self.app.get_ecs_mut().describe::<Name>(0);

        env_logger::init();

        let event_loop = EventLoop::with_user_event().build()?;
        event_loop.run_app(&mut self.app)?;

        println!("Starting engine loop...");

        println!("Quitting...");
        Ok(())

    }


}

