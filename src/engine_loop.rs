use macroquad::telemetry::frame;
use crate::sdl2::sdl_window::Renderer;
use crate::ecs::base_entity::Name;
use crate::ecs::base_entity::Transform;
use crate::ecs::sprite_renderer::SpriteRenderer;
use crate::ecs::ecs::ECS;
use std::path::PathBuf;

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

        let mut test_transform = Transform::new();
        let test_name = Name::new("prion item one".to_string());
        let test_sprite_renderer = SpriteRenderer::new(PathBuf::from("./assets/Debug.jpg"));

        test_transform.set_pos(100.0 , 100.0);
        test_transform.set_scale(0.5 , 0.5);

        self.ecs.get_ecs_mut().new_entity_component::<Transform>(1, test_transform);
        self.ecs.get_ecs_mut().new_entity_component::<Name>(1, test_name);
        self.ecs.get_ecs_mut().new_entity_component::<SpriteRenderer>(1, test_sprite_renderer);

        let mut test_transform = Transform::new();
        test_transform.set_pos(10.0, 10.0);
        test_transform.set_scale(0.8 , 0.8);

        self.ecs.get_ecs_mut().new_entity_component::<Transform>(1, test_transform);
        let test_sprite_renderer = SpriteRenderer::new(PathBuf::from("./assets/Debug.jpg"));
        self.ecs.get_ecs_mut().new_entity_component::<SpriteRenderer>(1, test_sprite_renderer);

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
                // will return false when exit event triggered
                if renderer.begin_frame() {

                    let renderables = self.ecs.get_all_similar_components::<SpriteRenderer>();

                    // get all renderable items
                    let mut renderable_items = Vec::new();
                    for renderable in renderables {
                        let (_, item) = renderable;
                        renderable_items.push(item);
                    }

                    let mut complete_renderable = Vec::<(&SpriteRenderer, &Transform)>::new();
                    let mut transforms = self.ecs.get_all_similar_components::<Transform>();
                    let mut iter = 0;
                    for transform in transforms.iter_mut()
                    {
                        let (_, item) = *transform;
                        let complete_item = (renderable_items[iter], item);
                        complete_renderable.push(complete_item);
                    }

                    // render all renderables
                    renderer.render(complete_renderable);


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

