use macroquad::telemetry::frame;
use crate::sdl2::sdl_window::Renderer;
use crate::ecs::base_entity::Name;
use crate::ecs::base_entity::Transform;
use crate::ecs::sprite_renderer::SpriteRenderer;
use crate::ecs::ecs::ECS;

use sdl2::*;
use sdl2::log::Category::Video;

pub struct EngineLoop{
    sdl: sdl2::Sdl,
    video: Option<sdl2::VideoSubsystem>,
    ecs: ECS,
    renderer: Option<Renderer>,
}

impl<'a> EngineLoop{

    pub fn new() -> EngineLoop
    {
        let sdl = sdl2::init().unwrap();


        EngineLoop{
            sdl: sdl,
            video: None,
            ecs: ECS::new(),
            renderer: None,

        }
    }

    fn create_renderer(&mut self) -> Result<(), String>
    {
        self.video = Some(self.sdl.video()?);

        if let Some(subsystem) = &self.video
        {
            self.renderer = Some(Renderer::new(subsystem, 800, 600, self.sdl.event_pump()?)?);
        }
        else {
            println!("No video subsystem");
        }

        Ok(())
    }

    pub fn start_engine_loop(&mut self)  -> Result<(), Box<dyn std::error::Error>> {

        self.ecs.get_ecs_mut().init_ecs();

        let test_transform = Transform::new();
        let test_name = Name::new("prion item one".to_string());
        let test_sprite_renderer = SpriteRenderer::new();

        self.ecs.get_ecs_mut().new_entity_component::<Transform>(1, test_transform);
        self.ecs.get_ecs_mut().new_entity_component::<Name>(1, test_name);
        self.ecs.get_ecs_mut().new_entity_component::<SpriteRenderer>(1, test_sprite_renderer);

        let mut test_transform = Transform::new();
        test_transform.set_pos(10.0, 10.0);

        self.ecs.get_ecs_mut().new_entity_component::<Transform>(1, test_transform);

        println!("______________________________________________");

        self.ecs.get_ecs_mut().describe_entity(1);
        println!("______________________________________________");

        self.ecs.get_ecs_mut().describe_entity(0);

        println!("______________________________________________");

        env_logger::init();

        println!("Initializing renderer");
        self.create_renderer();

        println!("Starting engine loop...");

        if let Some(renderer) = self.renderer.as_mut() {
            let mut frame_count = 0;
            loop {
                if renderer.begin_frame() {
                    frame_count = frame_count + 1;
                    renderer.end_frame();
                } else {
                    break;
                }
            }
        }


        println!("Quitting...");
        Ok(())

    }


}

